<p align="center">
  <img src="Images/GitHub-Assets/MES-Divider.svg" width="100%" alt="MES Divider">
</p>

<div dir="rtl" align="right">

# نقشه راه پروژه Forma | Forma Roadmap

این سند وضعیت قابلیت‌های موجود، مسیر توسعه آینده و نقاط مناسب برای مشارکت را نشان می‌دهد. برای شروع مشارکت، فایل [CONTRIBUTING.md](CONTRIBUTING.md) را مطالعه کنید.

**نسخه مبنای نقشه راه بالادستی: `v0.4.5`**

## ۱. قابلیت‌های پیاده‌سازی‌شده | Works Today

### هسته هندسی و مدل‌سازی

- هسته مش چندوجهی خالص Rust با قابلیت تولید هندسه Watertight.
- عملیات Boolean با امکان دسته‌بندی چند سوراخ در یک مرحله.
- عملیات Bevel، Shell، Subdivision از نوع Catmull–Clark با توجه به Crease، Voxel Remesh و QEM Decimate.
- ابزارهای Pipe، Loft، Sweep، Thread، Text3D و الگوهای تکرار خطی و شعاعی.

### زبان Forma-Pipe و کنترل صحت

- انتخاب‌گرهای معنایی برای انتخاب سطوح و لبه‌ها.
- جانمایی رابطه‌ای با عملگرهایی مانند `on` و `align`.
- پرس‌وجوهای هندسی `clearance()` و `section()`.
- اجرای تراکنشی و Rollback در صورت خطا.
- بررسی سخت‌گیرانه Manifold به‌صورت پیش‌فرض.
- دستور زبان GBNF برای تولید ساختاریافته توسط مدل‌های زبانی.

### نمایش و ورودی/خروجی

- رندر نرم‌افزاری چهارنما با زمان تقریبی اعلام‌شده حدود ۴ میلی‌ثانیه.
- تولید نقشه‌های برداری SVG.
- واردکردن GLB و OBJ و STL.
- صادرکردن GLB، STEP، 3MF، STL، OBJ، SVG و BLEND.

### افزونه چاپ سه‌بعدی (forma-print — Tier 1)

- Crate مستقل و اختیاری در `crates/forma-print` که از اعضای پیش‌فرض Build خارج است و طبق نقشه راه اثر صفر‌بایتی بر هسته پیش‌فرض دارد.
- ۱۸ پروفایل چاپگر، ۹ ماده و ۶ مشخصه Heat-set Insert.
- ۹ بررسی DFM مبتنی بر Rust.
- تولید Heatmap چهارنما برای DFM.
- جهت‌دهی خودکار قطعه.
- خروجی 3MF با Deflate و پشتیبانی AMS/MMU و خروجی STEP با واحد میلی‌متر.
- MCP Server اختیاری.
- پایگاه دانش RAG آفلاین در پوشه `research/`.
- مجموعه آزمون E2E شامل ۲۲۲ آزمون.

### توزیع و بسته‌بندی

- باینری Native و MCP با حجم تقریبی ۱٫۷ تا ۱٫۸ مگابایت.
- بسته npm مبتنی بر WASM با حجم تقریبی ۰٫۸ مگابایت.
- سرویس `forma-server` به‌صورت اختیاری.

> اندازه‌ها و زمان‌های اجرا، مقادیر گزارش‌شده در سند بالادستی هستند و با توجه به نسخه، سیستم‌عامل، تنظیمات Build و سخت‌افزار می‌توانند تغییر کنند.

## ۲. مراحل بعدی توسعه | Up Next

| مسیر توسعه | تمرکز | مستندات و طرح فنی | نقطه عطف |
|---|---|---|---|
| هسته و کیفیت ساخت | Fuzzing ابزارهای منحنی، محدودسازی Bevel، بررسی `--critique`، قراردادهای فضایی `assert`، ماکروهای `def` و پیش‌نمایش Cutaway/Wire | [craftsmanship.md](contribute/craftsmanship.md) | [Milestone #1](https://github.com/wrong-nebula/forma/milestone/1) |
| چاپ سه‌بعدی — Tier 2/3 | توسعه Tier 1؛ مکش و Hollowing برای SLA، چیدمان دوبعدی قطعات، اتصال Dovetail خودکار، مفصل و لولای PIP، نسخه WASM و ابزارهای اختیاری Slicer و ارسال LAN | [forma-print.md](contribute/forma-print.md) | [Milestone #2](https://github.com/wrong-nebula/forma/milestone/2) |
| افزونه Unreal Engine | Crate اختیاری، تولید Collision Hull با پیشوندهای `UCX_` و `UBX_`، UV2 برای Lightmap، LOD خودکار و خروجی `.usda` مبتنی بر OpenUSD | [forma-ue.md](contribute/forma-ue.md) | [Milestone #3](https://github.com/wrong-nebula/forma/milestone/3) |

## ۳. قابلیت‌های مؤجل | Later / Deferred

**Retopology چهارضلعی هم‌راستا با انحنا (forma-retopo)** در حال حاضر به تعویق افتاده و در حد بررسی امکان‌سنجی است. جزئیات در [retopo.md](contribute/retopo.md) آمده است.

## ۴. برنامه‌های مستقل خارج از هسته | Companion Apps

برای حفظ سرعت و حجم کم هسته Forma، برخی قابلیت‌ها قرار است در برنامه‌ها یا افزونه‌های مستقل توسعه یابند. این ابزارها از خروجی GLB موتور Forma استفاده خواهند کرد و بخشی از هسته اصلی محسوب نمی‌شوند:

- **رندرگر Headless مبتنی بر PBR و سبک EEVEE:** برنامه‌ای مستقل برای رندر بدون رابط گرافیکی، با الهام از رندرگر Blender و EEVEE.
- **ابزارهای شخصیت و انیمیشن:** شامل Character Rigging، Skinning، Shape Keys، Animation Retargeting و Map Baking.

## ۵. توضیحات تکمیلی و نکات اجرایی MES

موارد زیر تفسیر و پیشنهاد مستندسازی برای استفاده و نگهداری این Fork هستند؛ به معنی تعهد یا زمان‌بندی رسمی پروژه بالادستی نیستند.

1. **تفکیک وضعیت‌ها:** هر قابلیت باید با یکی از وضعیت‌های «تکمیل‌شده»، «در حال توسعه»، «برنامه‌ریزی‌شده» یا «مؤجل» ثبت شود. قابلیت‌های Tier 1 چاپ سه‌بعدی را نباید با Tier 2/3 یکی دانست.
2. **تعیین نسخه و شاخه:** وضعیت هر قابلیت باید همراه نسخه، Branch و Commit مرجع باشد. شماره نسخه به‌تنهایی برای اثبات وجود قابلیت در همه شاخه‌ها کافی نیست.
3. **معیار پذیرش فنی:** برای هر قابلیت هندسی، آزمون‌های Watertight، Non-Manifold، ابعاد، حجم، کیفیت مش و آزمون واردکردن در نرم‌افزار مقصد تعریف شود.
4. **اعتبار خروجی STEP:** لازم است در مستندات و نمونه‌ها روشن باشد که خروجی چندوجهی با مدل B-Rep تحلیلی یا NURBS تفاوت دارد.
5. **ایمنی چاپ سه‌بعدی:** DFM نرم‌افزاری جایگزین بررسی تلرانس، خواص ماده، انقباض، جهت لایه‌ها و آزمون فیزیکی قطعه نیست.
6. **MCP و امنیت:** ابزارهای MCP باید با آزمون Schema، کنترل ورودی، مسیرهای فایل، مجوز نوشتن و رفتار Rollback ارزیابی شوند. MCP فعلی Forma در این نسخه از STDIO استفاده می‌کند؛ هر نوع انتقال شبکه‌ای نیازمند مستندات و پیاده‌سازی جداگانه است.
7. **اندازه‌گیری عملکرد:** زمان رندر و حجم باینری باید همراه با مشخصات محیط، نسخه کامپایلر و فرمان Build گزارش شود تا نتایج قابل تکرار باشند.
8. **برنامه MES برای مستندات:** برای هر Release یک جدول تغییرات، وضعیت آزمون‌ها، محدودیت‌های شناخته‌شده و فهرست تغییرات اختصاصی MES اضافه شود.

## منابع

- [مخزن اصلی Forma](https://github.com/wrong-nebula/forma)
- [CONTRIBUTING.md](CONTRIBUTING.md)
- [مستندات مشارکت و طرح‌ها](contribute/README.md)
- [طرح افزونه چاپ سه‌بعدی](contribute/forma-print.md)
- [طرح افزونه Unreal Engine](contribute/forma-ue.md)
- [یادداشت‌های کیفیت هسته](contribute/craftsmanship.md)
- [امکان‌سنجی Retopology](contribute/retopo.md)

</div>

---

# Forma Roadmap

This document summarizes implemented capabilities, upcoming development tracks, and areas where contributors can help. Read [CONTRIBUTING.md](CONTRIBUTING.md) before starting work.

**Upstream roadmap baseline: `v0.4.5`**

## 1. Works Today

### Core geometry and modeling

- Watertight pure-Rust polygon mesh kernel.
- Boolean operations, including batched multi-hole operations.
- Bevel, shell, crease-aware Catmull–Clark subdivision, voxel remesh, and QEM decimation.
- Pipe, loft, sweep, thread, 3D text, and linear/radial patterns.

### Forma-Pipe and correctness

- Semantic selectors for edges and faces.
- Relational placement through `on` and `align`.
- Geometry queries such as `clearance()` and `section()`.
- Transactional execution and rollback on failure.
- Strict-by-default manifold checks.
- GBNF grammar for constrained language-model generation.

### Visualization and I/O

- Four-view software renderer (reported at approximately 4 ms).
- Vector SVG blueprint generation.
- GLB, OBJ, and STL import.
- GLB, STEP, 3MF, STL, OBJ, SVG, and BLEND export.

### 3D Printing Addon (`forma-print` — Tier 1)

- Standalone opt-in crate at `crates/forma-print`, excluded from default build members and reported as having zero impact on the default core binary.
- 18 printer profiles, 9 materials, and 6 heat-set insert specifications.
- 9 pure-Rust DFM checks.
- Four-view DFM heatmap PNGs.
- Automatic part orientation.
- Deflate-compressed AMS/MMU 3MF export and millimeter STEP export.
- Optional MCP server.
- Offline RAG research knowledge base in `research/`.
- 222 end-to-end tests under `tests/e2e/`.

### Distribution

- Native CLI/MCP binaries reported at approximately 1.7–1.8 MB.
- npm WASM package reported at approximately 0.8 MB.
- Optional `forma-server` service.

> Sizes and execution times are upstream-reported figures. Actual results vary by release, platform, build settings, and hardware.

## 2. Up Next

| Track | Focus | Notes / Blueprint | Milestone |
|---|---|---|---|
| Core & Craftsmanship | Curved-tool fuzzing, bevel clamping, `--critique` lint, spatial `assert` contracts, `def` macros, and cutaway/wire previews | [craftsmanship.md](contribute/craftsmanship.md) | [Milestone #1](https://github.com/wrong-nebula/forma/milestone/1) |
| 3D Printing — Tier 2/3 | Building on Tier 1; SLA suction-cup/hollowing, 2D plate nesting, automatic dovetail splitting, PIP hinges/joints, WASM package, optional slicer CLI and LAN dispatch | [forma-print.md](contribute/forma-print.md) | [Milestone #2](https://github.com/wrong-nebula/forma/milestone/2) |
| Unreal Engine addon | Opt-in crate, `UCX_`/`UBX_` collision hulls, lightmap UV2, automatic LODs, and OpenUSD `.usda` output | [forma-ue.md](contribute/forma-ue.md) | [Milestone #3](https://github.com/wrong-nebula/forma/milestone/3) |

## 3. Later / Deferred

**Curvature-aligned quad retopology (`forma-retopo`)** is deferred and currently represented by a feasibility note. See [retopo.md](contribute/retopo.md).

## 4. Separate Companion Apps (Outside Core Scope)

To keep the Forma core small and fast, the following capabilities are planned as separate applications or addons that consume Forma's GLB output rather than being built into the core:

- **Headless PBR / EEVEE-style renderer:** a standalone headless rendering application inspired by Blender's renderer and EEVEE.
- **Character and animation tools:** character rigging, skinning, shape keys, animation retargeting, and map baking.

## 5. Additional MES Documentation and Engineering Notes

The following points are recommendations for documenting and maintaining this fork. They are not upstream commitments or official delivery dates.

1. **Separate statuses:** Label every capability as shipped, in development, planned, or deferred. Do not conflate 3D-printing Tier 1 with Tier 2/3.
2. **Record version and branch:** Associate each feature status with a version, branch, and reference commit. A version number alone does not prove availability on every branch.
3. **Technical acceptance criteria:** Define watertightness, non-manifold, dimensions, volume, mesh quality, and target-application import tests for geometry features.
4. **STEP output accuracy:** Clearly distinguish faceted mesh-derived STEP from analytic B-Rep or NURBS geometry.
5. **3D-printing safety:** Software DFM checks do not replace tolerance analysis, material properties, shrinkage, layer orientation, or physical testing.
6. **MCP and security:** Test MCP schemas, input validation, file paths, write permissions, and rollback behavior. The current Forma MCP implementation uses STDIO; network transport requires separate implementation and documentation.
7. **Performance measurement:** Report render time and binary size together with environment, compiler version, and build command to make results reproducible.
8. **MES release documentation:** Each release should include a changelog, test status, known limitations, and a list of MES-specific changes.

## References

- [Upstream Forma repository](https://github.com/wrong-nebula/forma)
- [CONTRIBUTING.md](CONTRIBUTING.md)
- [Contributor blueprints](contribute/README.md)
- [3D printing addon](contribute/forma-print.md)
- [Unreal Engine addon](contribute/forma-ue.md)
- [Core craftsmanship notes](contribute/craftsmanship.md)
- [Retopology feasibility](contribute/retopo.md)

<p align="center">
  <img src="Images/GitHub-Assets/MES_Animated_Logo_640x480.svg" width="150" alt="MES Animated Logo">
</p>
