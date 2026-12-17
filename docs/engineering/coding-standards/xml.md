# XML and installer resources

Windows installer localization lives in `crates/zipeek-app/installer/en-US.wxl`; installer verification and bundle preparation are separate platform operations. XML definitions and localization identifiers are structured resources, not executable business logic.

- Keep well-formed namespaces, explicit attributes, stable resource identifiers and consistent escaping for text/attributes. Do not inject raw XML from user strings.
- Keep localization separate from installation logic and preserve identifiers referenced by packaging and verification. Avoid incidental changes to product identity, license terms, permissions or installation paths.
- Keep platform-specific metadata within its owning package; generated installer resources should be regenerated through approved tasks, not manually patched.
- Check XML syntax and resource references; verify actual native bundle/MSI behavior before claiming installation acceptance.

See [CI and packaging](../../build-deployment/ci.md), [PowerShell](powershell.md) and [release naming](../../build-deployment/release-naming.md).
