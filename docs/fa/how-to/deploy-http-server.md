<div dir="rtl" align="right">

# راهنمای استقرار Forma به صورت HTTP، Docker و Sandbox

این راهنما اجرای اختیاری `forma-server` را توضیح می‌دهد. سرویس HTTP با MCP مبتنی بر STDIO متفاوت است و از مسیر Build پیش‌فرض Cargo خارج شده تا حجم هسته CLI/MCP پایین بماند.

## ۱. ساخت و اجرای Native

```bash
cargo build --profile static-release -p forma-server
./target/static-release/forma-server --bind 127.0.0.1:8080 --workers 4
```

آدرس Bind و تعداد Worker را می‌توان از طریق متغیرهای `FORMA_BIND` و `FORMA_WORKERS` نیز تعیین کرد.

آزمون سلامت:

```bash
curl -s http://127.0.0.1:8080/health
```

## ۲. ساخت و اجرای Docker

```bash
docker build -t forma-server:0.4.5 .
docker run --rm -p 8080:8080 -e FORMA_WORKERS=4 forma-server:0.4.5
```

Dockerfile مخزن از Image نهایی سبک مبتنی بر `FROM scratch` استفاده می‌کند. قبل از استقرار، Dockerfile شاخه انتخابی و پورت واقعی را بررسی کنید.

## ۳. اجرای ارزیابی از طریق HTTP

نمونه درخواست برای دریافت GLB:

```bash
curl -sS -D - http://127.0.0.1:8080/v1/eval \
  -H 'Content-Type: application/json' \
  -d '{
    "code": "units(\"mm\")\np = box(40, 20, 6) | cut(cyl(5, 10))",
    "unit": "mm",
    "strict": true,
    "format": "glb"
  }' -o bracket.glb
```

با `format=json` گزارش متنی و شاخص‌های هندسی دریافت می‌شود. قالب‌های باینری شامل GLB، OBJ، STL، 3MF، STEP، PNG و SVG هستند.

## ۴. مسیرهای اصلی

| مسیر | کاربرد |
|---|---|
| `GET /health` | بررسی سلامت سرویس |
| `GET /spec` | دریافت مشخصات زبان و GBNF |
| `POST /v1/eval` | ارزیابی کد و تولید خروجی |
| `POST /v1/process` | پردازش Mesh ورودی Base64 و تولید خروجی |

## ۵. واردکردن Mesh بدون دسترسی به فایل‌سیستم میزبان

سرویس دسترسی مستقیم به فایل‌سیستم میزبان را غیرفعال می‌کند. برای واردکردن فایل، آن را در Map به صورت Base64 همراه درخواست ارسال کنید؛ کلید Map همان نامی است که در دستور `load("...")` استفاده می‌شود.

## ۶. محدودیت‌ها و ایمن‌سازی

- حداکثر بدنه درخواست 16 MiB است.
- تعداد Statementها در هر درخواست محدود است.
- تعداد Workerها و ظرفیت صف محدود است.
- درخواست Chunked پشتیبانی نمی‌شود و Content-Length لازم است.
- برای دسترسی خارج از Loopback، سرویس را پشت Reverse Proxy دارای TLS مانند Nginx، Caddy یا Envoy قرار دهید.
- ورودی‌های کاربر را اعتبارسنجی کنید و دسترسی نوشتن و مسیرهای خروجی را محدود نگه دارید.

</div>
