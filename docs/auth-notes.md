<!-- Modified for PPim by xiaokelongxia on 2026-11-16: branding and PPToken links; see NOTICE. -->
# Auth Notes

This document records the current Codex App auth boundary for PPim.

## Current Decision

PPim writes Codex App `auth.json` in a local ChatGPT-shaped token mode:

```json
{
  "auth_mode": "chatgptAuthTokens",
  "OPENAI_API_KEY": null,
  "tokens": {
    "id_token": "<local ChatGPT-shaped JWT>",
    "access_token": "<local ChatGPT-shaped JWT>",
    "refresh_token": "",
    "account_id": "acct_ppim_local"
  },
  "last_refresh": "2026-06-29T00:00:00Z"
}
```

Do not switch normal initialization to API-key-only auth. Pure API key mode can show plugins in newer Codex App builds, but upstream remote-control rejects it before PPim can bridge the session.

## Config Injection

`ppim configure-codex-app` writes:

- `chatgpt_base_url = "http://127.0.0.1:3847/backend-api"` for local backend fallback endpoints.
- A default `ai-gateway` provider at `http://127.0.0.1:3847/ai-gateway/v1`.
- `experimental_bearer_token = "dummy-token"` so model requests still authenticate to PPim through the provider.
- A local `openai-curated` marketplace entry when the cached curated catalog exists.
- Cleanup for old plugin-blocking flags such as `apps = false`, `plugins = false`, `computer_use = false`.
- Cleanup for old PPim-generated bundled remote plugin state.

PPim does not publish `openai-bundled` plugins through remote `list` or `installed` fallback. Bundled plugins, including `computer-use`, must come from Codex App's own local `openai-bundled` marketplace.

## Legacy Compatibility

One in-progress PPim build briefly wrote `OPENAI_API_KEY = "ppim-dummy-key"` without `auth_mode`. Current code treats that as legacy PPim-managed auth only so uninstall/cleanup can remove it safely. It is not the target auth shape.

The local `/backend-api/ps/plugins/*` fallback remains narrow:

- It serves cached `openai-curated` remote catalog/detail data.
- It provides read-only detail/skill fallback for old bundled remote IDs already stuck in UI/cache.
- It must not reintroduce bundled plugins into remote list/installed responses.
