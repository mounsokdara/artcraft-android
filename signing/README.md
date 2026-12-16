# PhotoCraft signing key (public on purpose)

This keystore is intentionally public. It exists only so the PhotoCraft APK can be signed and installed.
Do not use it for anything that needs a trusted identity.

| Field | Value |
| --- | --- |
| File | `signing/photocraft.jks` (PKCS12) |
| Store password | `android` |
| Key alias | `android` |
| Key password | `android` |
| Algorithm | RSA 2048, valid 100 years |
| Subject | `CN=Android, O=mounsokdara, C=KH` |

Sign an APK locally (needs the Android SDK build-tools):

```
ks_file=signing/photocraft.jks ks_pass=android key_alias=android key_pass=android \
  bash scripts/sign-apk.sh in.apk out.apk
```

In CI, the **Build APKs** workflow (`.github/workflows/build.yml`) signs every APK with this key. The **Release** workflow publishes them when you push a `v*` tag.
