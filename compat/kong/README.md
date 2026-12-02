# Kong exports

decK declarative files (`deck gateway dump`) as decK writes them, every
plugin field included. They are input for `rust-gateway import kong`
(`crates/gateway/tests/features/import_kong_report.feature`) and are never
edited to suit the kit: when one does not import as its scenario says, fix
the kit.

| Export | What it uses |
|---|---|
| `shop.yaml` | a global `cors` and `prometheus`; a service with `key-auth` and `rate-limiting`; routes split by method, one with a Lua `pre-function`, one with a `post-function`; two consumers with keys |
