# SouraRust

تطبيق أندرويد بسيط يعرض قائمة سور القرآن الكريم (114 سورة) مع عدد آيات كل سورة.
البيانات والمنطق في نواة Rust، والواجهة في Java وتتصل بالنواة عبر JNI.

## الهيكل

- `core/` — مكتبة Rust: بيانات السور + دوال JNI (اختبارات: `cargo test`).
- `app/` — مشروع أندرويد (Gradle، وحدة `app`).
- `.github/workflows/build-apk.yml` — اختبار النواة ثم بناء APK ورفعه كـ Artifact.

## البناء محلياً

```bash
# اختبار النواة
cd core && cargo test

# بناء APK (يحتاج Android SDK + NDK + cargo-ndk)
gradle assembleDebug
```

## الإصدارات (Releases)

إنشاء tag يبدأ workflow الإصدار، يبني نسخة release ويضيف الـ APK وملف SHA256SUMS إلى GitHub Release:

```bash
git tag v1.0.0
git push origin v1.0.0
```

## البناء عبر GitHub Actions

```bash
gh workflow run build-apk.yml
gh run list --workflow=build-apk.yml
gh run download -n Soura-debug-APK
```
