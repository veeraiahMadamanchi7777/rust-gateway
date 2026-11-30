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
    fields(doc, "_format_version services", "Kong export")
    if str(doc.get("_format_version")) != "3.0":
        raise ValueError("expected Kong 3.0 export")
    service = single(doc["services"], "service")
    fields(service, "name url routes", "service")
    route = single(service["routes"], "route")
    fields(route, "name paths strip_path", "route")
    if route.get("strip_path", True) is not True:
        raise ValueError("route requires strip_path")
    return service["name"], single(route["paths"], "path"), service["url"]


def mule(doc):
    fields(doc, "apiVersion kind metadata spec", "Flex export")
    if (doc["apiVersion"], doc["kind"]) != ("gateway.mulesoft.com/v1alpha1", "ApiInstance"):
        raise ValueError("expected a Flex ApiInstance")
    fields(doc["metadata"], "name", "metadata")
    spec = doc["spec"]
    fields(spec, "address services", "spec")
    address = urlsplit(spec["address"])
    if address.scheme != "http" or address.hostname != "0.0.0.0" or address.query or address.fragment:
        raise ValueError("expected plain HTTP wildcard listener")
    service = single(list(spec["services"].values()), "upstream")
    fields(service, "address", "upstream")
    return doc["metadata"]["name"], address.path.rstrip("/") or "/", service["address"]


def generic(doc):
    fields(doc, "name base_path upstream", "generic route")
    return doc["name"], doc["base_path"], doc["upstream"]


def render(name, path, upstream):
    if not re.fullmatch(r"[A-Za-z][A-Za-z0-9_-]*", name):
        raise ValueError("invalid proxy name")
    if not re.fullmatch(r"/(?:[A-Za-z0-9_-]+(?:/[A-Za-z0-9_-]+)*)?", path):
        raise ValueError("expected a literal base path")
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
    doc = yaml.safe_load(source.read_text())
    files = render(*{"kong": kong, "mulesoft": mule, "generic": generic}[kind](doc))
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
