# utoipa field `extensions` repro

Minimal reproduction for `#[schema(extensions(...))]` on `ToSchema` named-struct fields (utoipa 6.0, utoipa-gen 6.0.1): the extension lands on the property only for scalar fields. For arrays it moves onto `items`, and for component references it's dropped.

```console
$ cargo run
string            on property  {"description":"A string","type":"string","x-marker":true}
option_string     on property  {"description":"An optional string","type":["string","null"],"x-marker":true}
vec               MISSING      {"description":"A list of strings","items":{"type":"string","x-marker":true},"type":"array"}
option_vec        MISSING      {"description":"An optional list of strings","items":{"type":"string","x-marker":true},"type":["array","null"]}
reference         MISSING      {"$ref":"#/components/schemas/Color","description":"A component reference"}
option_reference  MISSING      {"oneOf":[{"$ref":"#/components/schemas/Color","description":"An optional component reference"},{"type":"null"}]}

$ cargo test
...
x-marker missing from: ["vec", "option_vec", "reference", "option_reference"]
```

See [ISSUE.md](ISSUE.md) for the bug report.
