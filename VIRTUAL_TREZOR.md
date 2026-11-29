# Virtual Trezor firmware fork

This fork is based on Trezor Core `2.13.0`, commit
`037e506db454691bda188df2803df2fc26c75f36`, which also contains the legacy
Trezor One `1.14.2` firmware. It supplies the firmware used by
[qpernil/virtual-trezor](https://github.com/qpernil/virtual-trezor).

The fork's `main` branch mirrors official upstream `main` without local changes.
The `virtual-trezor` branch carries the integration commits on the selected
release base. Fast-forwarding the mirror does not update the integration branch
or the downstream submodule pin.

The integration repository provides the Linux platform adapters, build scripts,
profiles, and tests. Its submodule pins an exact commit of this fork. Builds
consume committed source without applying or reverting patches.

The fork carries these changes as separate commits:

- Linux display, button, supervisor USB, and event-wait hooks, selected by the
  `VIRTUAL_TREZOR_HEADLESS_DISPLAY` and `VIRTUAL_TREZOR_SUPERVISOR_USB` build
  environment flags. The platform source paths and libraries are supplied by
  the integration build.
- OS randomness for the virtual MCU and secure-element paths when
  `VIRTUAL_TREZOR_OS_RNG=1`. These paths read `/dev/urandom`, fail closed on
  entropy errors, and exclude deterministic generators and reseeding APIs.
  Entropy-use flags record completed reads from the same OS entropy source;
  they do not imply independent physical TRNGs or hardware isolation. The
  ordinary upstream emulator retains its deterministic test randomness when
  this opt-in is absent.
- Const-trait syntax compatible with the tested stable Rust `1.99.1` compiler.
  The integration build uses `RUSTC_BOOTSTRAP=1` for upstream experimental
  language features. Compiler upgrades require revalidation.

The firmware builds the `qrcodegen-no-heap` crate from the QR Code generator
submodule. Cargo Vet covers the published `1.8.1` crate. The vendored source at
`3c6d0b3cefb4e049dc337e82237c9644399716a8` has also been reviewed against that
release, which was published from `49a66a2b8bb8f8852fd2e1deb00b8672f5760139`.
The source differences update alignment-pattern arithmetic, group digits and
alphanumeric characters into fixed-size chunks, and correct the doctest import
name. The manifest explicitly selects the same Rust 2015 edition. A comparison
of versions 1–40 and all four correction levels matched the release for 1,438
QR matrices and both over-capacity cases. Review the source differences again
when the submodule pin changes, since Cargo Vet checks the published source for
this path dependency.

The legacy integration replaces platform objects at link time. Safe 3 uses
model `T3B1`; the Linux worker is not production-authenticated Trezor hardware.

To update the base, import a selected official release from the read-only
`upstream` remote into `virtual-trezor`, resolve and review our changes, and validate them
through the integration repository before advancing its submodule pin. Keep
upstream release tags unchanged. The local source of record is the standalone
Mac checkout; lab checkouts consume published commits through Git.
