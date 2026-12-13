---
name: legado-book-source
description: >-
  Create, debug, and iterate Legado (阅读) book sources with the local
  legadoSkill knowledge base and the device MCP (URL from mcp_defaults.json,
  never hard-code DHCP IPs). Use when writing 书源, book sources, Legado rules,
  CSS/@js selectors, debug_source, save_source, or when the user asks to make/fix
  a source for 阅读/legado.
version: 1.0.0
license: MIT
metadata:
  hermes:
    tags: [legado, book-source, 书源, mcp, reading-app]
    related_skills: [legado-book-source-repair]
---

<!-- SOT: E:\Projects\agent-harness\rules\legado-book-source\SKILL.md
     Distributed to:
       - Claude Code: ~/.claude/skills/legado-book-source/
       - Codex: ~/.codex/skills/legado-book-source/
       - Cursor: ~/.cursor/skills/legado-book-source/
       - Hermes: %LOCALAPPDATA%\hermes\skills\software-development\legado-book-source/
     Keep agent copies identical to this file (manual sync or audit-hooks when available).
-->

# Legado Book Source

Write and verify Legado book sources against the **real app** via MCP.
Local Python debugger is only approximate; official Kotlin source and
device `debug_source` are authoritative.

Works on Claude Code, Codex, Cursor, and Hermes. Prefer the MCP tool
surface named `legado` (server may appear as `legado` / `user-legado`).

## Paths

| Role | Path |
|------|------|
| Knowledge repo | `.` (project root) |
| Official app source | `../legado` (junction: `legado/`) |
| Upstream Trae mega-skill archive | `skills/archive/SKILLV0.7.md` |
| Essential knowledge | `docs/reference/essential-knowledge-summary.md` |
| CSS rules | `skills/legado-book-source/references/css-rules.md` |
| JS Extensions | `skills/legado-book-source/references/js-extensions.md` |
| Crypto methods | `skills/legado-book-source/references/crypto-methods.md` |
| Source template | `skills/legado-book-source/references/source-schema-template.md` |
| Bypass verification | `skills/legado-book-source/references/bypass-verification.md` |
| Login and auth | `skills/legado-book-source/references/login-and-auth.md` |
| Example sources | `fixtures/samples/sources/` |

## Device MCP (`legado`)

- **SOT:** `config/mcp_defaults.json` — **never hard-code phone IPs in skills/prompts**
- **Multi-MCP memory:** `config/mcp_defaults.json` preserves multiple known devices/IPs under `endpoints: [...]`. When the active endpoint is unreachable, `source-cli` automatically probes all remembered endpoints before falling back to full subnet discovery.
  - View remembered endpoints: `source-cli mcp list --probe`
  - Add/remember new endpoint: `source-cli mcp add --url http://10.0.0.X:1236/mcp [--switch]`
  - Switch active endpoint: `source-cli mcp switch --url http://10.0.0.X:1236/mcp`
  - Auto-probe and select alive endpoint: `source-cli mcp probe`
  - Remove endpoint: `source-cli mcp remove --url http://10.0.0.X:1236/mcp`
- Read URL/token from `mcp_defaults.json`. On DHCP change or connect failure:
  ```
  source-cli discover --write --sync-cursor
  ```
- Phone MCP also auto-starts after boot / APK update when the in-app MCP switch was left on.
- Web UI: same host `:1122`
- **Create new sources / 找站:** `docs/guides/book-source-discovery.md` + `source-cli site-probe`
- **Repair failures:** skill **`legado-book-source-repair`** + `source-cli repair` (not ad-hoc Python)

Config locations — every agent launches the tiny shim **`legado-mcp`** (crate `source-mcp-shim`,
installed to `~/.cargo/bin/legado-mcp.exe`) instead of a LAN URL. The shim runs
`source-cli mcp relay` once per message; relay reads `mcp_defaults.json`, and when the phone is
unreachable it re-discovers (remembered endpoints → adb/ARP/subnet), rewrites the SOT and replays
`initialize`. So a DHCP change never requires editing agent configs, and a reinstalled source-cli
(`cargo install --path crates/source-cli --force`) is used on the **next call — no agent restart,
no `/mcp` reconnect**, and the running agent never locks `source-cli.exe`. Only changing the shim
crate itself needs one reconnect. Session / replayed init / rescan cooldown live in
`temp/mcp_bridge_state.json`. (`source-cli mcp bridge` is the older long-lived variant; not used in configs.)

| Agent | Config (`legado` entry) |
|-------|--------|
| Claude Code | `~/.claude.json` → `mcpServers.legado` = `{"type":"stdio","command":"<~/.cargo/bin/legado-mcp.exe>","args":[]}` |
| Cursor | `~/.cursor/mcp.json` → `mcpServers.legado` = `{"command":"<legado-mcp.exe>","args":[]}` |
| Codex | `~/.codex/config.toml` → `[mcp_servers.legado]` `command = '<legado-mcp.exe>'`, `args = []` |
| Hermes | `%LOCALAPPDATA%/hermes/config.yaml` → `mcp_servers.legado` (same command/args if added) |

`discover --sync-cursor` leaves command entries alone. If an agent still has a `url:` entry, switch it to
`legado-mcp` rather than updating the IP. Bridge logs go to the agent's MCP stderr log
(`[mcp-bridge] phone moved: A -> B`). Do **not** ask the user to hand-edit the IP.

Phone MCP switch off / app killed: the bridge still answers `initialize` + `tools/list` from
`temp/mcp_bridge_cache.json` (last good session), so the agent keeps the legado tools; tool calls
return `phone MCP unreachable … check the 阅读 app MCP switch` (rescan at most every 30s) and work
again as soon as the user turns MCP back on — no agent restart needed.

### Tools

| Tool | Use |
|------|-----|
| `list_sources` | Paginated summaries (`search`, `enabledOnly`, `offset`, `limit`; default page 100, max 500) |
| `get_source` | Read full JSON by `bookSourceUrl` |
| `save_source` | Write JS/JSON; optional `preserveEnabled`/`preserveGroup` (default true) |
| `debug_source` | Single-flight step debug (`url` + `key`); not for bulk |
| `start_check_sources` | Start multi-thread batch check (App 校验书源 logic) |
| `get_check_progress` | Poll batch check progress + paged results |
| `stop_check_sources` | Cancel batch check |
| `delete_sources` | Delete by URL list |
| `set_http_log_recording` | Toggle HTTP log capture |
| `get_http_logs` / `get_http_log` | Inspect redacted request logs |
| `clear_cookies` / `get_cookies` / `set_cookie` | CookieStore (App may expose; Cursor catalog may lag — prefer CLI) |

`debug_source` is single-flight. For bulk validation use `start_check_sources` then `get_check_progress`.
Prefer device MCP over local Python sim.

**CLI shortcuts (preferred for agents):**
```
# once per machine (puts source-cli on ~/.cargo/bin):
source-cli install   # or: cargo run -p source_cli -- install
# fallback local binary:
./crates/target/debug/source-cli.exe check channel
./crates/target/debug/source-cli.exe source scaffold --url http://www.example.com
./crates/target/debug/source-cli.exe source push --file temp/full_fix/cache/new_sources/foo.json
./crates/target/debug/source-cli.exe check clear-cookies --url http://www.example.com
```
Create checklist: `docs/guides/book-source-create.md`.
**Clear cookies:** always CLI (`check clear-cookies`). Do not wait for Cursor MCP to list `clear_cookies`.
`source-cli` talks to phone MCP in `config/mcp_defaults.json` (eval_js fallback if App lacks tool).
Avoid pasting huge BookSource JSON through IDE `save_source` (escaping breaks). Write a file → `source push`.
IDE `save_source` still arms `deep_active` via hook `mcp-save-source-closeout.py` — finish ledger+retro.

### Anti-block (rate / headers)

Bulk check and PC HTML probes must avoid triggering site WAF/bans:
- Pace **per host** (do not only raise global threadCount).
- Keep/reuse the source’s headerMap / UA / cookies when fetching for fixes — **except** when CookieStore holds a throttle cookie (`ss_search_delay`): then clear cookies and/or `enabledCookieJar=false`.
- Mass 403/空页/搜索失效 may mean blocking — back off before rewriting rules.
- **Search list=0 but「获取成功」:** open HTTP log **before** rewriting bookList. Tiny body with `alert("搜索间隔")` = throttle, not bad CSS.

### Bulk check on PC (precheck + batched MCP)

Do **not** dump thousands of sources at `threadCount=100` in one MCP call.
Phone heap is limited; PC should filter and page:

1. Export / list `bookSourceUrl`s (`list_sources` pages, or local URL file).
2. DNS precheck on PC:
   ```bash
   source-cli check precheck --urls-file urls.txt --concurrency 200 --out temp/precheck.json
   ```
3. Optionally disable/tag dead hosts on device:
   ```bash
   source-cli check disable-dead --precheck-json temp/precheck.json --disable --tag
   ```
4. Batch authoritative App check (50–100 URLs per call, wait until idle):
   ```bash
   source-cli check full --urls-file urls.txt --precheck-json temp/precheck.json \
     --batch-size 80 --thread-count 64 --keyword 我的 --report temp/batch_check_report.json
   ```
   (Or run lightweight batch directly: `source-cli check batch --urls-file urls.txt --report temp/batch_check_report.json`)
5. Multi-phone: shard URLs across devices with `source-cli check shard`.
6. Or drive the same flow via agent MCP tools (`start_check_sources` / `get_check_progress`).

Device-side check uses AIMD concurrency, host token buckets, work-stealing,
priority by respondTime, Bloom dedup, EWMA skip, hedged domain probe, TOC sampling,
skip-discovery-when-search-ok, batched DB writes, body caps, and DNS circuit-breaking.

Research (why not extract JVM engine): `docs/research/pc-check-engine.md`.

### Agent call notes

- **Cursor**: discover server (often `user-legado`), then call tools.
- **Claude / Codex / Hermes**: use whatever MCP invoke API the host exposes for server `legado`.
- If tools are missing: reload MCP / restart agent; confirm phone service on `:1236`.
- After updating app MCP tools, rebuild/reinstall the app and restart MCP service.
## Workflow (3 phases)

```
- [ ] Phase 0 (找站): site-probe → pick make_candidate  [optional]
- [ ] Phase 1: gather (no save yet)
- [ ] Phase 2: draft rules from real HTML
- [ ] Phase 3: save + device debug + fix loop
```

**Full create checklist (traps + CookieJar + debug keys + CLI path):**
`docs/guides/book-source-create.md`

### Phase 0 — Discovery (找站 / 出版 / 公版)

Use when the user asks to **find sites** or make **出版/公版/古籍** sources — not when repairing an existing URL.

1. `source-cli check channel` (must idle).
2. Batch gate **new URLs** (not only the publish ledger):
   ```
   source-cli site-probe --url https://example.com \
     --out temp/full_fix/queues/site_probe.json
   ```
   Or `--urls-file urls.txt` (lines: `url|kind|note`).  
   Known 出版 seeds ledger: `--preset publish` (mostly static; add `--include-sourced` to recheck).
3. Only draft rows with `discovery=make_candidate`. Skip `skip_waf` / `skip_vpn` / `skip_app` / `skip_pdf` / `skip_catalog`.
4. Reuse phone inventory first: `list_sources --search 出版|公版|名著|古登堡`.
5. Full guide + traps: `legadoSkill/docs/guides/book-source-discovery.md`
6. Seeds SOT: `legadoSkill/config/site_candidates_publish.json` (append useful finds as `candidate` or `sourced`).

**Kind → keyword tips:** Gutenberg `Alice`; ctext `论语`; mixed `红楼`.  
**Traps:** ctext TOC must be absolute `https://ctext.org/...`; Gutenberg often one 全文 HTML chapter; never rewrite selectors on CF challenge HTML; MCP `save_source` may ignore `customOrder` unless `preserveOrderWeight=false`.

### Core Agent Heuristics & Directives (智能体排错心法与行为引导)

1. **单向诊断单链 (Strict Diagnostic Chain)**：
   书源排查与修复必须单向进行：`搜索 -> 详情 -> 目录 -> 正文`。
   - 搜索未通不查详情，详情未通不调目录，目录未通不碰正文；
   - 目录为空时，优先排查是否“搜索直接跳转但被降级”或“命中空假详情”，严禁未查搜索直接盲修目录。

2. **常见症状速查急救箱 (Troubleshooting Heuristics)**：
   - **搜索返回空列表但状态码 200**：首要怀疑站点搜索频控，检查 HTTP 日志是否包含 `alert("搜索间隔")`、`验证码` 或 `Checking your browser`。严禁在此类 HTML 上重写选择器。
   - **正文内嵌广告链接**：优先改用 `@ownText`（仅提取当前标签直接文本，排除子标签内广告与跳转）；
   - **页面动态加载返回空壳**：在请求 URL 后添加逗号与选项 `,{"webView": true}`（在二级字段如 `chapterUrl`，必须使用正则末尾追加 `##$##,{"webView":true}`）；
   - **章节列表反序**：在列表选择器最前面加减号 `-`（如 `-ul.chapters li`）进行原生反转；
   - **多域名健康轮询**：若站点经常换域名，在 `@js:` 中通过备选域名数组做探测。

3. **极简主义与实用准则 (Pragmatic Engineering)**：
   - 遵循“能抓到内容的方法就是好方法”：CSS 能解不写正则，正则能解不套 JS；
   - 遇到卡点直接注入 `java.log(result)` 打印中间状态，以真实日志为准，严禁主观凭空猜测。

### Phase 1 — Gather (do not save)

1. Read `docs/reference/essential-knowledge-summary.md`; skim CSS rules and similar
   sources under `fixtures/samples/sources/` or `archive/legacy-assets/`.
2. Detect site charset (response header / meta / probe fetch).
3. Fetch **raw HTTP HTML** (not DevTools DOM). Save under
   `legadoSkill/temp/` if useful. Use a browser tool only when the site
   needs JS/WebView.
4. Note search URL shape (GET vs POST), list/detail/toc/content URLs.

### Phase 2 — Draft

1. Build selectors from **raw HTML** only.
2. Prefer CSS short form (`.name@text`, `#id@text`, `.a.b@href`).
3. Handle lazy cover (`data-src` / `@data-src`), merged info fields,
   pagination (`nextTocUrl` / `nextContentUrl`).
4. **Multi-TOC containers** (笔趣阁 `list-charts`, ttks 最新+全部, etc.): do **not**
   hardcode `.0`/`.1`. Prefer `@js` that picks the container with the most chapter links.
5. **Relative ajax toc:** `tocUrl`/`ajax_index.html` → `@js: baseUrl + 'ajax_index.html'`.
6. **PC body empty / m. OK:** keep desktop search+TOC; rewrite chapter fetch to `m.` sibling.
7. Set `checkKeyWord` to a **rare title fragment** (not 「我的」) for the book you care about.
8. For JS rules: Rhino; prefer `var`; use `java.*` helpers. See
   `skills/legado-book-source/references/js-extensions.md` when needed.
9. When unsure, read official Kotlin under
   `legado/app/src/main/java/io/legado/app/`.

### Phase 3 — Save and verify on device

1. Write JSON under `temp/full_fix/cache/new_sources/<host>.json`
   (optional start: `source-cli source scaffold --url …` then rewrite from HTML).
2. `source-cli check channel` (idle) → `source-cli source push --file …`
   (binary: `source-cli install` or `crates/target/debug/source-cli.exe` — see create guide).
   Prefer `source push` over IDE MCP `save_source` so `deep_active` is claimed
   (IDE save still claims via afterMCP hook — still must close-out).
3. `debug_source` with a real search keyword. If **list=0**:
   - Prefer `source-cli diagnose` (auto HTTP-log sniff for 搜索间隔).
   - Or `set_http_log_recording(true)`, re-debug once, read `get_http_log`.
   - Throttle (`搜索间隔` / `ss_search_delay`): **`source-cli check clear-cookies`** + `enabledCookieJar=false`.
   - CF needing cookies: `enabledCookieJar=true` + `webView:true`; still blocked → skip.
   - **Do not** rewrite `bookList` on throttle/challenge HTML.
4. Prove detail/toc/content with an **absolute** book URL (or `++URL`).  
   **Never** use `::URL` for that — `::` is 发现/explore.
5. `start_check_sources` with `checkDiscovery=false`, keyword = `checkKeyWord`,
   `timeoutMs` ≥ `verify_timeout_ms` in mcp_defaults (slow hosts ≥180000).
   `debug_source` `timeoutSec` ≥ `debug_timeout_s` (raise if mid-content truncated).
6. Only claim success on device `校验成功`.
7. **Phase 4 close-out (mandatory, same as repair — do not wait for reminder):**
   ```
   source-cli ledger append --url … --step check --result '校验成功'|fail:…|skip:…
   source-cli retro append --url … --status fixed|skip|fail \
     --trap '…' --skill-fix 0|1 --script-fix '…'
   ```
   Novel trap → update create/repair skill **and** harness (`diagnose_tips` / patch / sniff)
   or `no_auto:<理由>` → `git commit` before next site.
   `source push` already claims `deep_active`; unsealed blocks `progress next`.

## Hard rules

- Real HTML > browser rendered DOM.
- Official Kotlin in `E:/Projects/legado` > Python debugger.
- Device MCP debug > local simulation.
- Do not invent unsupported BookSource fields; mirror working examples.
- Keep tokens out of committed book-source JSON; MCP auth lives in agent configs.
- Search empty + HTTP ok → **check throttle/WAF body first**, then selectors.
- After meaningful book-source work, optionally write L3 memory via
  `audit-hooks l3 write "..."` (see `l3-memory-client` skill).

## Common traps (create path)

| Trap | Signal | Fix |
|------|--------|-----|
| `empire_cms_search_path` | list=0 but 浏览器手动提交表单能搜到; searchUrl 是 `/e/search/index.php` | 帝国CMS(EmpireCMS)真实搜索脚本是 `/e/search/indexsearch.php`（多 "search" 几个字），不是 `index.php`；改路径，不动 selector |
| `booksourceurl_typo_masked_by_absolute_url` | bookSourceUrl 域名打错但 debug 仍能搜到 | searchUrl/exploreUrl 用了绝对 URL 绕过了错误域名，掩盖问题；用 curl/探针分别测两个域名确认哪个真实可解析，订正 bookSourceUrl 后 save+delete 旧记录 |
| `ss_search_delay_cookie` | list=0; body `搜索间隔`; Cookie `ss_search_delay` | **`source-cli check clear-cookies`** + `enabledCookieJar=false` |
| `cookiejar_cf_needs_on` | CF search empty without cookies | jar true + webView; else skip/manual |
| `multi_toc_pick_longest` | TOC only latest N chapters | @js max link-count container |
| `relative_ajax_toc` | ajax_index relative → toc empty | `baseUrl + 'ajax_index.html'` |
| `desktop_empty_mobile_content` | PC content empty; m. readable | hybrid chapter URL to m. |
| `debug_colon_explore` | used `::URL` expecting detail | absolute URL or `++URL` |
| `check_keyword_too_broad` | first search hit bad/empty book | rarer `checkKeyWord` + matching check keyword |
| `multi_list_charts_toc` | 笔趣阁 list-charts `.1` only latest | same as multi_toc_pick_longest |
| CF Turnstile | webView 仍搜索失效 | skip / loginUrl 手工过验证 |
| IDE `save_source` escape | JSON 解析失败 / 规则被截断 | `source-cli source push --file` |
| PC curl OK / phone list=0 | 同公网 IP + 手机 Cookie 已限流 | clear phone cookies；少用 PC 连搜同域 |
| `source-cli` not found | command not found | `crates/target/debug/source-cli.exe` or `cargo install --path crates/source-cli` |
| `whole_site_waf_pretends_one_chapter_empty` | 用户报"某书某章内容空"但其实是源**整站被 WAF / 域名失效**拦死；fresh search 和单章直访都 302→第三方(google.com / 停车页)。`debug_source` 表现为"列表为空,按详情页解析" → 章节 URL 也跳到 google | **先验证全站可达再改规则**: curl `/so/{key}` + 单章直访, 都跨域就归档源 + 推荐同站族替代(如 `bqquge` → `biquge2345`、`shudugu` → 其它笔趣阁). **绝对不动 `ruleContent`/`ruleToc`** —— 站点死了改规则无效. 还要沿 `bookSourceUrl` 的跨域重定向链 (`.com → .org → google`) 追到底, 别被中间跳板误导 |
| `push_does_not_disable_source` | `source-cli source push --file <enabled-false.json>` 后 `source list` 仍显示 `enabled: true`; 新规则的 `enabled: false` 被 MCP `save_source` 的 `preserveEnabled=true` 默认行为吃掉. CLI 无覆盖 flag | **CLI 不能禁用既有源**. 归档路径: `source-cli source get --url … > temp/archive_<host>_full.json` 备份 → `source-cli source delete --urls <url>`. 不要 push 一个 `enabled:false` 替身期望它"覆盖", 会被 preserve. (详 §Disable 流程) |

## Disable / archive a live source (don't try push)

`source push` 不能禁用既有源（见上表 trap 行）。要归档一个源：

1. **备份**：`source-cli source get --url "https://<host>" > temp/archive_<host>_full.json`（完整 JSON，含 exploreUrl / ruleContent / ruleToc 等，方便以后 migrate 或借鉴规则）。
2. **删除**：`source-cli source delete --urls "https://<host>"`。删除后源从手机端消失，规则仅在 `temp/archive_*` 和 `temp/full_fix/cache/diagnose/*.json` 留底。
3. **close-out**：`ledger append --url … --step check --result 'fail:…'` + `retro append --url … --status fail --trap '<trap_from_repair_skill>' --skill-fix --script-fix 'no_auto:<≥8 char reason>'`。
4. **不要** push 一个 `enabled: false` 替身期望它覆盖——会被 preserve，且 `source list` 仍报 enabled。

## When MCP is missing

Fallback: write JSON under `legadoSkill/temp/` and tell the user to import
via Web `:1122` or the app UI.

## Extra reference

- **Create checklist:** `docs/guides/book-source-create.md`
- **Discovery guide:** `docs/guides/book-source-discovery.md`
- Upstream Trae skill archive: `skills/archive/SKILLV0.7.md`
- Architecture: `docs/reference/repair-adapter-architecture.md`
- Charset guide: `skills/legado-book-source/references/encoding-guide.md`
- Install notes: `MULTI_AGENT_SETUP.md`
