# Migration: Apigee bundles work unchanged

A standing rule for every session: **an Apigee bundle is the primary input and
must never need editing.** Someone moving from Apigee points their existing
build at this gateway and it works, or is told exactly what does not.

## The rules

1. **The bundle is the input.** An `apiproxy/` or `sharedflowbundle/` directory
   or zip, as Apigee's UI, the Maven deploy plugin or `apigeecli` produces it, is
   accepted as it is: XML declaration, `DisplayName`, empty `Properties` and
   `FaultRules`, descriptor metadata, `VirtualHost`, real backend URLs. If a
   bundle has to be edited to deploy, that is a bug in the gateway.
2. **Apigee's names, defaults and faults.** Every feature is configured with
   Apigee's own XML element and attribute names, with Apigee's defaults when
   they are absent, and fails with Apigee's fault names, error codes and
   statuses. These come from `docs.cloud.google.com/apigee/docs` and are cited
   above the scenario that pins them (`BDD.md`).
3. **Additions are optional.** Anything this gateway adds (an element, an
   attribute, a property, a configuration file) is optional and never required
   for an Apigee feature to work. A bundle with no additions behaves as on Apigee.
4. **Nothing is silently ignored.** An element or attribute the gateway does not
   support is reported by name, by this rule:
   - **Error, the bundle is refused** (`validate` exits 1, deploy answers 400
     and the revision in service keeps serving): a policy type the gateway does
     not have; configuration a policy cannot honour and that would change what
     the proxy does to messages (for example `XMLPayload` in ExtractVariables).
     The policy's factory returns the error, naming the element.
   - **Warning, the bundle deploys** (`validate` and `deploy` print
     `warning: ...`, `migrate-check` lists it as partially supported and exits
     1): an element, attribute or target property the gateway does not read, so
     the proxy runs but may behave differently from Apigee (for example Quota's
     `Distributed`, a target's `SSLInfo`).
   - **Accepted without a report:** what configures nothing here and nothing
     that changes behaviour on Apigee either: `DisplayName`, `Description`,
     `async`, an empty `Properties` or `FaultRules`, descriptor metadata,
     `VirtualHost` (hosts come from environment groups, as on Apigee X),
     `AssignTo@transport`.
5. **A `<Payload>` is sent as written.** The content of a `<Payload>` belongs to the message: the
   XML loader keeps its inner text exactly (`Element::raw`: whitespace, sibling order, comments,
   CDATA), YAML carries it as `_raw`, and `convert` writes it back unchanged.
6. **YAML is a mirror.** The YAML form is a one-to-one rendering of the XML
   (`rust-gateway convert`). A feature is designed in XML first; YAML never has
   a feature the XML lacks.

## `rust-gateway migrate-check`

```sh
rust-gateway migrate-check path/to/bundle        # a directory or a zip
```

prints one line per policy, endpoint and stray file:

- **supported**: everything in it is acted on;
- **partially supported**: it deploys, and the named elements, attributes or
  target properties are not acted on;
- **unsupported**: it cannot be deployed (the reason is given);

then a summary. The exit code is 0 when everything is supported, 1 when anything
is partially supported or unsupported, 2 when the path is not a bundle.

Policies are judged three ways: the registry has the policy type; the policy's
own factory accepts the configuration (so the report cannot disagree with a
deployment); and every element and attribute in the file is in the table of
what the policy reads. Endpoints are judged against the tables in
`crates/gateway/src/migrate/endpoints.rs`. Files outside the directories the
gateway loads (such as `integration-endpoints/`) are listed as unsupported.

## The table of what each policy reads

`crates/gw-policies/src/supported/` holds one entry per policy, one file per
category or family (`traffic.rs`, `security.rs`, `jwt.rs`, `oauth.rs`, `extension.rs`, and the
`mediation/` and `xml_security/` directories):

```rust
PolicySupport {
    kind: "SpikeArrest",
    reads: &["Rate", "Rate@ref", "Identifier", "Identifier@ref", ...],
},
```

`"Name"` is an element the policy reads (matched by name anywhere under the
policy), `"Name@attr"` an attribute on it, `"@attr"` an attribute on the policy
root, `"Name/*"` an element whose content belongs to the user (a `Payload`).
An entry written as a path from the policy root (`"Syslog/SSLInfo/KeyStore"`,
`"Syslog/Message@contentType"`) matches only at that path.

**Policy authors:** when a policy starts reading an element or attribute, add it
to its entry in the same change; when you add a policy, add its entry (a test
fails otherwise: `crates/gw-policies/tests/supported.rs`). List only what the
code acts on. An element that is parsed and then ignored stays out, so that it
keeps being reported. The same goes for the endpoint tables when the loader or
the runtime learns something new.

Write an entry as a path when the element is read in one place only: an
element written elsewhere in the policy is then reported. MessageLogging and
JavaScript are written as paths; the other tables still match by name, so for
them an element read in one place is not reported where it appears elsewhere in
the same policy. Convert a table when you next change its policy.

## The `compat/` bundles

`compat/` holds realistic Apigee-style bundles (see `compat/README.md`).
`crates/gateway/tests/features/compat.feature` deploys every one unchanged and
calls it. They are input, never fixtures to adjust: when one fails, fix the
gateway. A scenario blocked by a gap listed in `STATUS.md` is tagged
`@known-gap` until the gap is closed. Add a bundle when you meet Apigee
configuration that none of them covers.

## For every session

- New feature: an Apigee-style bundle or inline Apigee XML is the scenario's
  input; no gateway-only configuration is needed to make it work.
- New element support: add it to the table, and remove any `@known-gap` tag it
  closes.
- Something you cannot support yet: make the factory refuse it by name, or
  leave it out of the table so it is reported. Then list it in `STATUS.md`.
