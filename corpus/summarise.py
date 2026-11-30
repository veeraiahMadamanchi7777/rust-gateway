"""Summarise a corpus run into results.json.

Reads the raw outputs that run.sh wrote (one validate and one migrate-check
run per bundle) and the bundle files themselves, as data only.

Usage: python3 -I summarise.py manifest.json cache_dir raw_dir out.json gateway_commit
"""
import json
import os
import re
import sys
from collections import Counter, defaultdict

STATUS_LINE = re.compile(r"^  (supported|partially supported|unsupported) +(.*?)  \((.*)\)$")
LABEL = re.compile(r"^(\S+) `(.*)`$")
ROOT_TAG = re.compile(r"<([A-Za-z_][\w.-]*)")
# Endpoint-level features looked for in proxies/, targets/ and sharedflows/.
ENDPOINT_FEATURES = [
    "HTTPTargetConnection", "LocalTargetConnection", "HostedTarget", "ScriptTarget",
    "EventFlow", "SSLInfo", "LoadBalancer", "HealthMonitor", "Authentication",
    "GoogleAccessToken", "GoogleIDToken", "PostClientFlow", "DefaultFaultRule",
    "FaultRule", "Properties", "VirtualHost", "RouteRule", "ConnectTimeoutInSec",
]


def read(path, default=""):
    try:
        with open(path, encoding="utf-8", errors="replace") as f:
            return f.read()
    except OSError:
        return default


def root_tag(text):
    """The first element name in an XML file, skipping the prolog and comments."""
    text = re.sub(r"<\?.*?\?>|<!--.*?-->|<!DOCTYPE[^>]*>", "", text, flags=re.S)
    m = ROOT_TAG.search(text)
    return m.group(1) if m else None


def xml_files(d):
    try:
        names = sorted(os.listdir(d))
    except OSError:
        return []
    return [os.path.join(d, n) for n in names if n.lower().endswith(".xml")]


def scan_bundle(bdir, kind):
    """What the bundle's files hold, read independently of the gateway."""
    policies = []
    for f in xml_files(os.path.join(bdir, "policies")):
        tag = root_tag(read(f))
        if tag:
            policies.append(tag)
    flows = "proxies targets" if kind == "proxy" else "sharedflows"
    features = Counter()
    for sub in flows.split():
        for f in xml_files(os.path.join(bdir, sub)):
            text = read(f)
            for name in ENDPOINT_FEATURES:
                if re.search(r"<%s[\s>/]" % name, text):
                    features[name] += 1
    try:
        dirs = set(os.listdir(bdir))
    except OSError:
        dirs = set()
    if "integration-endpoints" in dirs:
        features["IntegrationEndpoint (integration-endpoints/)"] += 1
    resources = sorted(os.listdir(os.path.join(bdir, "resources"))) if "resources" in dirs else []
    return policies, features, resources


def parse_migrate(text):
    findings, current = [], None
    for line in text.splitlines():
        m = STATUS_LINE.match(line)
        if m:
            label = m.group(2)
            lm = LABEL.match(label)
            current = dict(status=m.group(1), kind=lm.group(1) if lm else "file",
                           name=lm.group(2) if lm else label.strip("`"),
                           file=m.group(3), notes=[])
            findings.append(current)
        elif line.startswith("      ") and current is not None:
            current["notes"].append(line.strip())
    return findings


def gap_items(finding):
    """Each unsupported or unread element named by one finding."""
    items = []
    for note in finding["notes"]:
        if note.startswith("not read by this gateway: "):
            for part in note[len("not read by this gateway: "):].split(", "):
                items.append(("not read", part.strip()))
        else:
            # Name the policy type so the item is comparable across bundles;
            # drop the policy's own name.
            note = re.sub(r"(<OAuthV2>) `[^`]*`", r"\1", note)
            items.append(("refused", "%s: %s" % (finding["kind"], note)))
    return items


def main():
    manifest_path, cache, raw, out, gateway_commit = sys.argv[1:6]
    manifest = json.load(open(manifest_path))
    by_id = {b["id"]: b for b in manifest["bundles"]}
    results = []
    for n in sorted(f[:-3] for f in os.listdir(raw) if f.endswith(".id")):
        bid = read(os.path.join(raw, n + ".id")).strip()
        b = by_id[bid]
        name = b["repository"].split("github.com/")[1]
        bdir = os.path.join(cache, name.replace("/", "__"), b["path"])
        r = dict(id=bid, repository=b["repository"], commit=b["commit"], path=b["path"], kind=b["kind"])
        if not os.path.isdir(bdir):
            r["outcome"] = "not fetched"
            results.append(r)
            continue
        policies, features, resources = scan_bundle(bdir, b["kind"])
        v_rc = int(read(os.path.join(raw, n + ".validate.rc"), "-1").strip() or -1)
        m_rc = int(read(os.path.join(raw, n + ".migrate.rc"), "-1").strip() or -1)
        v_out = read(os.path.join(raw, n + ".validate.out"))
        m_out = read(os.path.join(raw, n + ".migrate.out"))
        findings = parse_migrate(m_out)
        if m_rc == 2 or (m_rc not in (0, 1)):
            outcome = "parse failure"
        elif v_rc != 0 or any(f["status"] == "unsupported" for f in findings):
            # migrate-check's "unsupported" is the policy factory refusing the
            # configuration, which is what a deploy's trial build runs.
            outcome = "would not deploy"
        elif m_rc == 1:
            outcome = "deploys partly"
        else:
            outcome = "deploys fully"
        r.update(
            outcome=outcome,
            validate=dict(exit=v_rc, errors=[l for l in v_out.splitlines() if l.startswith("error")],
                          warnings=sum(1 for l in v_out.splitlines() if l.startswith("warning"))),
            migrate_check=dict(exit=m_rc, findings=findings,
                               error=next((l for l in m_out.splitlines() if l.startswith("error")), None)),
            tools_disagree=(v_rc == 0) != (not any(f["status"] == "unsupported" for f in findings) and m_rc in (0, 1)),
            policy_types=sorted(Counter(policies).items()),
            endpoint_features=dict(sorted(features.items())),
            resource_dirs=resources,
        )
        results.append(r)

    # Aggregates.
    loaded = [r for r in results if r.get("outcome") not in ("parse failure", "not fetched")]
    outcomes = Counter(r.get("outcome") for r in results)

    ptype_bundles = defaultdict(set)
    ptype_status = defaultdict(Counter)
    for r in results:
        for t, _ in r.get("policy_types", []):
            ptype_bundles[t].add(r["id"])
        for f in (r.get("migrate_check") or {}).get("findings", []):
            if f["file"].split("/")[1:2] == ["policies"]:
                ptype_status[f["kind"]][f["status"]] += 1
    policy_table = []
    for t, ids in sorted(ptype_bundles.items(), key=lambda kv: (-len(kv[1]), kv[0])):
        st = ptype_status.get(t, Counter())
        if st["unsupported"] and not st["supported"] and not st["partially supported"]:
            support = "unsupported"
        elif st["unsupported"] or st["partially supported"]:
            support = "partial"
        elif st["supported"]:
            support = "supported"
        else:
            support = "not reached (only in bundles that failed to load)"
        policy_table.append(dict(policy_type=t, bundles=len(ids), support=support,
                                 instances=dict(st)))

    gaps = defaultdict(set)
    for r in results:
        for f in (r.get("migrate_check") or {}).get("findings", []):
            for how, item in gap_items(f):
                gaps[(how, item)].add(r["id"])
    gap_table = [dict(item=item, kind=how, bundles=len(ids))
                 for (how, item), ids in sorted(gaps.items(), key=lambda kv: (-len(kv[1]), kv[0][1]))]

    feat = Counter()
    for r in results:
        for k in r.get("endpoint_features", {}):
            feat[k] += 1
    feat_table = [dict(feature=k, bundles=c) for k, c in feat.most_common()]

    summary = dict(
        repositories_found=len(manifest["repositories"]),
        repositories_included=sum(1 for x in manifest["repositories"] if x["status"] == "included"),
        bundles_found=len(manifest["bundles"]),
        bundles_included=sum(1 for x in manifest["bundles"] if x["status"] == "included"),
        bundles_run=len(results),
        bundles_loaded=len(loaded),
        outcomes=dict(outcomes),
        proxies=sum(1 for r in results if r["kind"] == "proxy"),
        shared_flows=sum(1 for r in results if r["kind"] == "sharedflow"),
        validate_passes_but_migrate_check_unsupported=sum(
            1 for r in results if r.get("validate", {}).get("exit") == 0
            and any(f["status"] == "unsupported" for f in r["migrate_check"]["findings"])),
        migrate_check_clean_but_validate_fails=sum(
            1 for r in results if r.get("validate", {}).get("exit", 0) != 0
            and r["migrate_check"]["exit"] == 0),
    )
    doc = dict(
        description="Result of corpus/run.sh: rust-gateway (release build, --features javascript) validate and migrate-check on every included bundle. outcome: deploys fully = migrate-check reports everything supported; deploys partly = validate passes and migrate-check reports only partially supported items; would not deploy = validate fails or migrate-check reports an unsupported item (the policy factory refuses it, as a deploy trial build does); parse failure = the bundle could not be loaded.",
        gateway_commit=gateway_commit,
        summary=summary,
        policy_types=policy_table,
        gaps=gap_table,
        endpoint_features=feat_table,
        parse_failures=[dict(id=r["id"], error=r["migrate_check"]["error"] or "\n".join(r["validate"]["errors"]))
                        for r in results if r.get("outcome") == "parse failure"],
        bundles=results,
    )
    with open(out, "w") as f:
        json.dump(doc, f, indent=1)
        f.write("\n")
    print(json.dumps(summary, indent=1))


if __name__ == "__main__":
    main()
