<div dir="rtl" align="right">

# مرجع API: MCP، JavaScript/TypeScript و HTTP

این صفحه خلاصه قراردادهای رابط برنامه‌نویسی Forma در نسخه مبنای **0.4.5** است. نام فیلدها، توابع، متدها و مقادیر Enum به زبان اصلی نگه داشته شده‌اند تا در کد قابل استفاده باشند.

## ۱. رابط MCP مبتنی بر STDIO و JSON-RPC 2.0

- **باینری Native:** `forma-mcp`
- **بسته npm:** `forma-3d-mcp` یا فرمان `forma-3d mcp`
- **انتقال:** پیام‌های JSON-RPC 2.0 خط‌به‌خط از طریق stdin/stdout
- **نسخه پروتکل:** `2024-11-05`
- **متدهای پشتیبانی‌شده:** `initialize`، `ping`، `tools/list`، `tools/call`

### ابزارها

| ابزار | ساختار ورودی | رفتار |
|---|---|---|
| `eval` | `{ code: string, strict?: boolean }` | اجرای تراکنشی Forma-Pipe؛ مقدار پیش‌فرض `strict=true` است. در خطا یا شکست ناورداهای سخت‌گیرانه، تغییرات بازگردانی می‌شوند. |
| `inspect` | `{ topic?: "deform" | "curves" | "uv" | "normals" | "remesh" | "scene" }` | بدون topic وضعیت صحنه و ناورداها را می‌دهد؛ با topic مشخصات حوزه مربوط را برمی‌گرداند. |
| `tx` | `{ action: "checkpoint" | "rollback" | "undo" | "reset", tag?: string }` | Snapshotهای صحنه را مدیریت می‌کند؛ tag پیش‌فرض `default` است. |
| `export` | `{ path: string, part?: string, scene?: boolean, size?: integer }` | فایل‌های GLB، STEP، 3MF، STL، OBJ، SVG، PNG و BLEND (با Blender محلی) را صادر می‌کند. اندازه PNG پیش‌فرض 512 است. |

نکته: فیلدهای ورودی واقعی هر نسخه را با پاسخ `tools/list` و مستندات همان شاخه تطبیق دهید. در برخی مسیرها ابزار Export چند مسیر خروجی را نیز می‌پذیرد.

## ۲. API جاوااسکریپت، TypeScript و WebAssembly

بسته `forma-3d` وابستگی Runtime خارجی ندارد و در Entry Pointهای مخصوص Node.js، مرورگر و Edge عرضه می‌شود.

### توابع سطح بالا

| تابع | امضا | مقدار بازگشتی |
|---|---|---|
| `loadForma` | `loadForma(wasmSource?, opts?)` | `Promise<FormaEngine>` |
| `evalPipe` | `evalPipe(code, opts?)` | `Promise<FormaObservation>` |
| `exportMesh` | `exportMesh(code, format?, opts?)` | `Promise<Uint8Array>` |
| `renderPng` | `renderPng(code, size?, opts?)` | `Promise<Uint8Array>` |
| `drawSvg` | `drawSvg(code, opts?)` | `Promise<string>` |
| `getSpec` | `getSpec(opts?)` | `Promise<string>` |
| `getSpecTopic` | `getSpecTopic(topic, opts?)` | `Promise<string>` |

قالب‌های پشتیبانی‌شده در `exportMesh` شامل `glb`، `step`، `stp`، `3mf`، `stl`، `obj`، `svg` و `png` هستند.

### نوع‌های اصلی TypeScript

- `WasmSource`: ماژول یا Instance از WebAssembly، یک FormaEngine، ArrayBuffer، Response، URL، رشته یا Promise یکی از این مقادیر.
- `LoadFormaOptions`: گزینه `fresh?: boolean`؛ در صورت true یک Instance جدید ساخته می‌شود.
- `SessionEvalOptions`: شامل `dialect?`، `strict?` و `unit?`؛ مقدار پیش‌فرض strict برابر true و dialect برابر pipe است.
- `EvalOptions`: گزینه‌های SessionEvalOptions به‌علاوه `wasm?`.
- `ExportOptions`: گزینه‌های EvalOptions به‌علاوه `part?` و `size?`.
- `FormaObservation`: شامل `ok`، `elapsed_ms`، `parts`، `diff`، `warnings` و `text`.
- `FormaInvariants`: شامل تعداد رأس‌ها، یال‌ها، وجه‌ها، وضعیت Watertight، Non-Manifold، حجم، مساحت، Bounding Box و Tags.

### نمونه Node.js

```javascript
import { evalPipe, exportMesh, renderPng } from "forma-3d";
import { writeFile } from "node:fs/promises";

const code = `
  units("mm")
  part = box(30, 20, 4) | cut(cyl(3, 8))
`;

const observation = await evalPipe(code, { strict: true });
console.log(observation.text);

const glb = await exportMesh(code, "glb");
await writeFile("part.glb", glb);

const png = await renderPng(code, 512);
await writeFile("part.png", png);
```

### Session و مدیریت وضعیت

- `engine.spec(opts?)`: دریافت مشخصات زبان یا GBNF.
- `engine.specTopic(topic)`: دریافت مشخصات یک حوزه مانند curves یا scene.
- `engine.createSession()`: ساخت Session پایدار.
- `session.setUnit(unit)`: تعیین واحد مدل.
- `session.eval(code, opts?)`: اجرای کد روی صحنه موجود.
- `session.inspect()`: خواندن وضعیت فعلی بدون تغییر آن.
- `session.tx(action, tag?)`: مدیریت Checkpoint و بازگشت.
- `session.exportBytes(format, opts?)`: خروجی یک قطعه یا تصویر.
- `session.exportSceneBytes()`: خروجی GLB چندگرهی از همه قطعات نام‌گذاری‌شده.
- `session.invariants(part?)`: دریافت شاخص‌های هندسی.
- `session.free()`: آزادسازی Handle مربوط به WASM.

اگر فراخوانی WASM با `WebAssembly.RuntimeError` شکست بخورد، موتور داخلی Cache مربوط به Instance را تخلیه می‌کند تا فراخوانی بعدی بتواند Instance سالمی بسازد.

## ۳. سرویس HTTP اختیاری forma-server

این سرویس از Build پیش‌فرض Cargo خارج است و باید جداگانه ساخته شود:

```bash
cargo build --profile static-release -p forma-server
```

### تنظیمات اجرا

| گزینه CLI | متغیر محیطی | مقدار پیش‌فرض |
|---|---|---|
| `--bind` | `FORMA_BIND` | `127.0.0.1:8080` |
| `--workers` | `FORMA_WORKERS` | تعداد پردازنده‌های در دسترس با محدودیت 1 تا 8 |

### مسیرهای HTTP

| روش و مسیر | ورودی | پاسخ |
|---|---|---|
| `GET /health` | بدون ورودی | JSON شامل status، version و workers |
| `GET /spec` | پارامترهای اختیاری gbnf، dialect و topic | متن مشخصات زبان |
| `POST /v1/eval` | JSON شامل code، strict، dialect، format، size، part، unit و assets | JSON، متن یا فایل باینری خروجی |
| `POST /v1/process` | JSON شامل asset_base64، input_format، output_format، scale، decimate و سایر گزینه‌ها | فایل Mesh یا Render پردازش‌شده |

### نمونه درخواست

```bash
curl -sS http://127.0.0.1:8080/v1/eval \
  -H 'Content-Type: application/json' \
  -d '{
    "code": "units(\"mm\")\np = box(40, 20, 6) | cut(cyl(5, 10))",
    "strict": true,
    "format": "glb"
  }' -o part.glb
```

### Headerهای پاسخ باینری

- `X-Forma-Exec-Ms`: مدت اجرای درخواست بر حسب میلی‌ثانیه
- `X-Forma-Watertight`: مقدار true یا false
- `X-Forma-NonManifold`: تعداد یال‌های Non-Manifold
- `X-Forma-Verts` و `X-Forma-Faces`: تعداد رأس و وجه

### محدودیت‌های امنیتی و ظرفیت

- دسترسی مستقیم به فایل‌سیستم میزبان غیرفعال است؛ فایل ورودی باید از طریق Map مبتنی بر Base64 ارسال شود.
- حداکثر تعداد Statement در هر درخواست 1024 است.
- حداکثر اندازه بدنه درخواست 16 MiB است.
- بدنه Chunked پشتیبانی نمی‌شود و Content-Length لازم است.
- صف Worker محدود است؛ در اشباع صف، پاسخ 503 برمی‌گردد.
- برای دسترسی خارج از Loopback، سرویس را پشت Reverse Proxy دارای TLS قرار دهید.

## ۴. انتخاب رابط مناسب

- **MCP:** بهترین گزینه برای Agent تعاملی که باید مدل را بسازد، بررسی کند و خروجی بگیرد.
- **CLI:** مناسب اسکریپت، CI و گردش‌کارهای قابل تکرار.
- **JavaScript/WASM:** مناسب برنامه Node.js، مرورگر و Edge.
- **HTTP Server:** مناسب معماری Client/Server و سرویس‌دهی به چند مصرف‌کننده؛ این سرویس با MCP STDIO یکسان نیست.

</div>
