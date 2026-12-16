# Data migration, coexistence and cutover

Date: 2026-12-16.

Action: `N0.A3`.

This document defines how Neo coexists with the Epiphyllum C++ emulator and how
user data is treated during transition.

## 1. Principles

1. **No destruction.** Neo never deletes or overwrites Legacy data without
   explicit user confirmation.
2. **Separate directories during coexistence.** Neo and Legacy do not share
   internal state, cache or active configuration.
3. **Documented reading, not code reading.** Migration derives from documented
   behavior, not from C++ source transcription.
4. **Save states are not migrated initially.** The format depends on internal
   machine state and cannot compromise clean-room.
5. **Rollback possible.** Removing Neo must not prevent using Legacy.
6. **Final identity is still decided before distribution.** `N8.A2` decides the
   final identifiers.

## 2. Data domains

| Domain | Legacy source | Neo destination | Policy |
|---|---|---|---|
| Global configuration | Legacy user data | separate Neo directory | import by user choice, preserving source |
| Per-game configuration | Legacy user data | separate Neo directory | import scopes, without re-signifying unknown keys |
| 3DS game saves | Legacy save area | Neo save area | import only when the title is supported; no overwrite without confirmation |
| NAND/system data | Legacy user data | Neo user data | import if required for boot; record version and hashes |
| Shader cache | Legacy cache | Neo cache | **do not migrate**; start empty to avoid incompatibility |
| Save states | Legacy states | Neo states | **do not migrate** in this phase |
| Logs | Legacy logs | Neo logs | preserve optional read for diagnostics |
| Frontend configuration | Legacy frontend | Neo frontend | import only preferences with documented equivalent |
| ROM list/paths | Legacy frontend | Neo frontend | import paths, without copying ROMs |

## 3. Configuration and per-game adjustment

The Neo configuration contract must:

- have global and per-game scopes;
- allow explicit inheritance, equivalent to `/use_global`;
- validate values and fall back to deterministic default when invalid;
- not reuse persistent keys with different meaning;
- read old configuration without changing it;
- record source and version of every imported value;
- allow undoing the import by removing the Neo directory.

Import is a frontend/host adapter, not a core process.

## 4. Directories and identity

Legacy currently uses the identity documented in its project:

- `epiphyllum-emu` data directory;
- Android vanilla `org.epiphyllum.emu`;
- macOS bundle `Epiphyllum.app`, identifier `org.epiphyllum.emu`;
- Google Play flavor remains `io.github.lime3ds.android` until RC.

For Neo:

- the vertical slice must use a separate versioned directory;
- Neo must detect the documented Legacy directories for optional import;
- on Android, an identical `applicationId` would replace the Legacy app; final
  identity requires explicit developer decision in `N8.A2`;
- no final identity is announced before cutover.

## 5. Boot and migration behavior

When Neo finds Legacy data:

1. do not change the source directory;
2. offer explicit import;
3. record what was imported and what was ignored;
4. keep a read-only mode for diagnostics;
5. warn when save states or shader cache are not migrated.

When Neo does not find Legacy data, it creates its own directory.

## 6. Parity and replacement criterion

Cutover may only be considered when, at minimum:

- vertical slice C1–C7 is complete;
- measured target titles have a compatibility ledger;
- OpenGL and Vulkan have feature, test and validation parity;
- frame generation has a functional path and validated fallback;
- differential testing against Legacy has run;
- the data contract is implemented;
- distribution identity is decided;
- license and third-party inventory are audited;
- performance meets recorded targets.

No "replacement" announcement happens before measured parity.

## 7. Legacy discontinuation plan

Discontinuation happens in phases:

1. **Coexistence:** Legacy distributes, Neo develops in a separate directory.
2. **Optional migration:** users can import data without losing Legacy.
3. **Measured parity:** target titles validated in Neo.
4. **Cutover:** developer decision after proof and packaging validation.
5. **Legacy maintenance:** shutdown defined in `N9.A1`, without rushed removal
   of identity or data.

## 8. Risks

- **Android identity collision:** using the same `applicationId` may replace
  the Legacy app; final decision must consider coexistence.
- **Incompatible cache:** migrating a shader cache can cause visual failures.
- **Incompatible save states:** promising migration without an own format would
  compromise debugging and trust.
- **Persistent key:** reusing a name with different meaning breaks existing
  configuration.
- **User data:** no user data may be used as a test artifact.

## 9. Sources

- [`architecture.md`](architecture.md)
- [`testing.md`](testing.md)
- [`licenses.md`](licenses.md)
- [`fsr3_license_audit.md`](fsr3_license_audit.md)
- Public Legacy documentation about distribution identity and migration.
- [`../TODO.md`](../TODO.md)
</content>