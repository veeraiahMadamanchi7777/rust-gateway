# Apigee Maven config plugin configuration

Configuration as the Apigee Maven config plugin keeps it, applied
unchanged by `rust-gateway apply`
(`crates/gateway/tests/features/apply_config.feature`).

- `single/edge.json`: the single-file form (`orgConfig`, `envConfig`,
  `apiConfig`), shaped like the plugin's `samples/APIandConfig/HelloWorld/edge.json`.
- `multi/`: the multi-file form, with the plugin's sample
  `keystores.json`, `aliases.json` (the `keycertfile` entry),
  `references.json`, `resourcefiles.json`, `appGroups.json`,
  `appGroupApps.json` and `importAppGroupAppKeys.json` from
  `samples/EdgeConfig/resources/edge`, and a `caches.json` from the 1.x
  plugin's samples.
- `files/`: what those entries point at. `backend.pem` / `backend.key`
  are a self-signed test certificate and its key, made for these tests.
