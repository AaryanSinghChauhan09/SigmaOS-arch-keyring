# SigmaOS-arch-keyring

Arch Linux keyring management for GPG keys.

## Description

SigmaOS component for managing Arch Linux GPG keys used for package signing. Provides CLI commands to add, remove, list, and filter keys by status.

## Features

- GPG key management with ID, fingerprint, name, email
- Key status tracking (Unknown, Revoked, Expired, Valid)
- Filter valid and revoked keys
- JSON persistence at `$XDG_STATE_HOME/sigmaos/arch-keyring.json`

## Usage

```bash
# Add a key
sigmaos-arch-keyring add 12345678 ABCD1234EFGH5678 "SigmaOS Developer" dev@sigmaos.org valid

# List all keys
sigmaos-arch-keyring list

# List valid keys only
sigmaos-arch-keyring list-valid

# List revoked keys
sigmaos-arch-keyring list-revoked

# Remove a key
sigmaos-arch-keyring remove 12345678
```

## See Also

- [SigmaOS-pacman](https://github.com/AaryanSinghChauhan09/SigmaOS-pacman)
- [SigmaOS-arch-repo-add](https://github.com/AaryanSinghChauhan09/SigmaOS-arch-repo-add)
- [SigmaOS-reflector](https://github.com/AaryanSinghChauhan09/SigmaOS-reflector)
