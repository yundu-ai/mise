# Mise Recipes Workflow & MCP `2026-07-28` Examples

## 1. End-to-End Schema.org Pack & Validate Example

```bash
mise-cli --json doctor
mise-cli --json validate docs/examples/contracts/valid-recipe.json
mise-cli --json pack docs/examples/contracts/valid-recipe.json --out ./sample.mise --name "Sample Pack"
mise-cli --json validate ./sample.mise
mise-cli --json import ./sample.mise
```

## 2. MCP `2026-07-28` JSON-RPC Frames (`stdio` or `POST /mcp`)

### Discover Capabilities
```json
{"jsonrpc":"2.0","id":1,"method":"server/discover","params":{}}
```

### List Policy-Permitted Tools (Draft 2020-12 Schemas)
```json
{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}
```

### Observe Semantic Tree Summary
```json
{"jsonrpc":"2.0","id":3,"method":"resources/read","params":{"uri":"ironside://semantic/summary"}}
```

### Propose a Reviewable `RecipeDraft` (Safe Agent Write)
```json
{
  "jsonrpc": "2.0",
  "id": 4,
  "method": "tools/call",
  "params": {
    "name": "mise.propose_draft",
    "arguments": {
      "title": "Ginger Steamed Cod",
      "base_servings": 2.0,
      "rationale": "Draft proposed via MCP 2026-07-28 awaiting human confirmation"
    }
  }
}
```
