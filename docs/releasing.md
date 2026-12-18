# Releasing

## Once

Create the key that signs the Android app:

```sh
keytool -genkeypair -v -keystore openscqplus-release.keystore -alias openscqplus -keyalg RSA -keysize 4096 -validity 10000
```

Keep the file and its password safe and out of the repository: updates must be signed with the same key.

Then add these repository secrets:

- `ANDROID_KEYSTORE_BASE64`: the keystore file, encoded as base64
- `ANDROID_KEYSTORE_PASSWORD`
- `ANDROID_KEY_ALIAS`
- `ANDROID_KEY_PASSWORD`

## Each release

1. Set the version in `android/app/build.gradle.kts` (and raise `versionCode`), `gui/Cargo.toml`, `packaging/macos/Info.plist` and `packaging/windows/setup.iss`.
2. Push a tag such as `v1.2.0`. The build workflow drafts a release with every file attached.
3. Check the draft and publish it.
