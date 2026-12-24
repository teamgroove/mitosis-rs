# Penpot plugin (deployed copy)

These four files are the built output of the plugin source at
`penpot-mitosis-plugin`. They live here because Penpot loads a plugin's
`manifest.json` over `fetch` from a different origin, so the host must send
`Access-Control-Allow-Origin`. Wasmer Edge does not, jsDelivr does.

Install in Penpot with:

```
https://cdn.jsdelivr.net/gh/teamgroove/mitosis-rs@main/integrations/penpot/manifest.json
```

Do not edit these files here. Change the source, rebuild, and copy again.
