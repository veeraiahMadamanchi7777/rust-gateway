"""Convert a single plain HTTP proxy to an Apigee XML bundle. Requires PyYAML."""
import argparse
import io
import re
import sys
import zipfile
from pathlib import Path
from urllib.parse import urlsplit
from xml.etree import ElementTree as ET

import yaml


def fields(obj, allowed, location):
    if not isinstance(obj, dict):
        raise ValueError(f"{location} must be a mapping")
    extra = set(obj) - set(allowed.split())
    if extra:
        raise ValueError(f"{location}: unsupported fields {sorted(extra)}")


def single(items, label):
    if not isinstance(items, list) or len(items) != 1:
        raise ValueError(f"expected one {label}")
    return items[0]


def kong(doc):
    fields(doc, "_format_version services routes _info", "Kong export")
    if str(doc.get("_format_version")) != "3.0":
        raise ValueError("expected Kong 3.0 export")
    service = single(doc["services"], "service")
    fields(service, "name id tags url protocol host port path routes", "service")
    routes = list(service.get("routes", []))
    for referenced in doc.get("routes", []):
        ref = referenced.get("service")
        if isinstance(ref, dict):
            fields(ref, "name id", "route.service")
            if not ref or any(service.get(k) != v for k, v in ref.items()):
                raise ValueError("unresolved route.service")
        elif not ref or ref not in (service.get("name"), service.get("id")):
            raise ValueError("unresolved route.service")
        routes.append({k: v for k, v in referenced.items() if k != "service"})
    route = single(routes, "route")
    fields(route, "name id tags paths strip_path", "route")
    if route.get("strip_path", True) is not True:
        raise ValueError("route requires strip_path")
    if "url" in service:
        if {"host", "protocol", "port", "path"} & service.keys():
            raise ValueError("ambiguous service URL")
        upstream = service["url"]
    else:
        host = service["host"]
        if not re.fullmatch(r"[A-Za-z0-9.-]+", host):
            raise ValueError("unsupported service host")
        port = service.get("port")
        path = service.get("path") or ""
        if path and not path.startswith("/"):
            raise ValueError("invalid service path")
        upstream = service.get("protocol", "http") + "://" + host
        if port is not None:
            if type(port) is not int or not 1 <= port <= 65535:
                raise ValueError("invalid service port")
            upstream += f":{port}"
        upstream += path
    return service["name"], single(route["paths"], "path"), upstream


def mule(doc):
    fields(doc, "apiVersion kind metadata spec", "Flex export")
    if (doc["apiVersion"], doc["kind"]) != ("gateway.mulesoft.com/v1alpha1", "ApiInstance"):
        raise ValueError("expected a Flex ApiInstance")
    fields(doc["metadata"], "name namespace", "metadata")
    spec = doc["spec"]
    fields(spec, "address services", "spec")
    address = urlsplit(spec["address"])
    if address.scheme != "http" or address.hostname != "0.0.0.0" or address.query or address.fragment:
        raise ValueError("expected plain HTTP wildcard listener")
    service = single(list(spec["services"].values()), "upstream")
    fields(service, "address routes", "upstream")
    base = address.path.rstrip("/")
    target = service["address"]
    rows = []
    for route in service.get("routes", [{}]):
        fields(route, "config rules", "Flex route")
        config = route.get("config", {})
        fields(config, "destinationPath", "Flex route config")
        destination = config.get("destinationPath", "")
        if destination and not re.fullmatch(r"(/[A-Za-z0-9_-]+)+", destination):
            raise ValueError("unsupported destinationPath")
        for rule in route.get("rules", [{}]):
            fields(rule, "path", "Flex rule")
            prefix = ""
            captured = ""
            if rule:
                match = re.fullmatch(r"((?:/[A-Za-z0-9_-]+)*)\(((?:/[A-Za-z0-9_-]+)*)/\.\*\)", rule["path"])
                if not match:
                    raise ValueError("unsupported Flex path rule")
                captured = match[2]
                prefix = match[1] + captured
            rows.append((doc["metadata"]["name"], (base + prefix) or "/", target.rstrip("/") + destination + captured))
    return rows


def generic(doc):
    fields(doc, "name base_path upstream", "generic route")
    return doc["name"], doc["base_path"], doc["upstream"]


def render(name, path, upstream):
    if not re.fullmatch(r"[A-Za-z][A-Za-z0-9_-]*", name):
        raise ValueError("invalid proxy name")
    if not re.fullmatch(r"/(?:[A-Za-z0-9_-]+(?:/[A-Za-z0-9_-]+)*)?", path):
        raise ValueError("expected a literal base path")
    if re.search(r"[\s<>]", upstream):
        raise ValueError("upstream requires a concrete URL")
    url = urlsplit(upstream)
    if url.scheme not in ("http", "https") or not url.hostname or url.username is not None or url.query or url.fragment:
        raise ValueError("invalid upstream URL")
    proxy = ET.Element("ProxyEndpoint", name="default")
    ET.SubElement(ET.SubElement(proxy, "HTTPProxyConnection"), "BasePath").text = path
    ET.SubElement(ET.SubElement(proxy, "RouteRule", name="default"), "TargetEndpoint").text = "default"
    target = ET.Element("TargetEndpoint", name="default")
    ET.SubElement(ET.SubElement(target, "HTTPTargetConnection"), "URL").text = upstream
    return {f"apiproxy/{name}.xml": ET.tostring(ET.Element("APIProxy", name=name)),
            "apiproxy/proxies/default.xml": ET.tostring(proxy),
            "apiproxy/targets/default.xml": ET.tostring(target)}


def convert(kind, source):
    if kind == "apigee":
        with zipfile.ZipFile(source) as archive:
            roots = [n for n in archive.namelist() if re.fullmatch(r"apiproxy/[^/]+\.xml", n)]
            if ET.fromstring(archive.read(single(roots, "proxy descriptor"))).tag != "APIProxy":
                raise ValueError("expected APIProxy descriptor")
        return source.read_bytes()
    if kind == "mulesoft":
        documents = list(yaml.safe_load_all(source.read_text()))
        rows = []
        listener = None
        for doc in documents:
            endpoints = mule(doc)
            address = urlsplit(doc["spec"]["address"])
            identity = (address.scheme, address.hostname, address.port or 80)
            if listener and identity != listener:
                raise ValueError("multiple Flex listeners require separate deployments")
            listener = identity
            rows.extend(endpoints)
        if not rows:
            raise ValueError("no Flex routes")
        files = {}
        paths = set()
        for index, (name, path, upstream) in enumerate(rows):
            if path in paths:
                raise ValueError("ambiguous Flex path")
            paths.add(path)
            parts = render(rows[0][0], path, upstream)
            if index:
                endpoint = f"route-{index}"
                for folder in ("proxies", "targets"):
                    root = ET.fromstring(parts.pop(f"apiproxy/{folder}/default.xml"))
                    root.set("name", endpoint)
                    ref = root.find("./RouteRule/TargetEndpoint")
                    if ref is not None:
                        ref.text = endpoint
                    parts[f"apiproxy/{folder}/{endpoint}.xml"] = ET.tostring(root)
            files.update(parts)
    else:
        doc = yaml.safe_load(source.read_text())
        files = render(*{"kong": kong, "generic": generic}[kind](doc))
    output = io.BytesIO()
    with zipfile.ZipFile(output, "w", zipfile.ZIP_DEFLATED) as archive:
        for path, content in files.items():
            archive.writestr(path, content)
    return output.getvalue()


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("source_type", choices=["kong", "mulesoft", "generic", "apigee"])
    cli.add_argument("source", type=Path)
    cli.add_argument("output", type=Path)
    args = cli.parse_args()
    try:
        data = convert(args.source_type, args.source)
        with args.output.open("xb") as destination:
            destination.write(data)
    except (ValueError, KeyError, TypeError, AttributeError, OSError, yaml.YAMLError, zipfile.BadZipFile, ET.ParseError) as error:
        cli.exit(2, f"Migration failed: {error}\n")
