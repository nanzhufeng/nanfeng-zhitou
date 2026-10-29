# Source-shared development Runtime contracts

This Windows development package compiles the original App contract source at
`apps/desktop-mobile/src-tauri/src/bin/mobile-broker-source-contract.rs` directly.
Its Runtime modules and financial assertions are shared, not copied. Only the
existing unstable identity and OS-key fixture boundaries remain synthetic.

The binary does not consume the App GUI library, so it avoids building that
package's staticlib/cdylib for this contract. It is not an App build, installer,
Android artifact, real account test or signed delivery.

Use the project `scripts/cargo.ps1`, existing test profile, fixed D cache,
jobs=1/offline and the monitored runner recorded in the current M3 SO handoff.
Before compiling, that runner must check dependency paths/versions/options,
Windows dependencies, features and original bin path against the App manifest.
The manifests intentionally mirror that Windows configuration; a parity failure
stops the run instead of silently drifting. App build dependencies and Android
JNI are not this Windows binary's contract, and App production profiles remain
unchanged.

The monitored source list and separate runner hash are an explicit receipt scope,
not a claim to contain the full dependency graph. Review manifest-relative paths
before adding resource access: the currently included Runtime modules do not use
`CARGO_MANIFEST_DIR`, and fixtures supply their own exclusively owned temporary
identity/finance roots. See
`docs/ADR_M3_SPINOFF_SOURCE_APPLICATION_DELIVERY_20261011.md` and the current
`docs/PROJECT_STATUS.md` for evidence and remaining delivery gaps.
