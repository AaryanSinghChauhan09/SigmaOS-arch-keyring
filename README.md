# SigmaOS-pacman-keyring

SigmaOS keyring management for GPG keys.

## Description

SigmaOS component for managing SigmaOS GPG keys used for package signing. Provides CLI commands to add, remove, list, and filter keys by status.

## Features

- GPG key management with ID, fingerprint, name, email
- Key status tracking (Unknown, Revoked, Expired, Valid)
- Filter valid and revoked keys
- JSON persistence at `$XDG_STATE_HOME/sigmaos/pacman-keyring.json`

## Usage

```bash
# Add a key
sigmaos-pacman-keyring add 12345678 ABCD1234EFGH5678 "SigmaOS Developer" dev@sigmaos.org valid

# List all keys
sigmaos-pacman-keyring list

# List valid keys only
sigmaos-pacman-keyring list-valid

# List revoked keys
sigmaos-pacman-keyring list-revoked

# Remove a key
sigmaos-pacman-keyring remove 12345678
```

## See Also

- [SigmaOS-pacman](https://github.com/AaryanSinghChauhan09/SigmaOS-pacman)
- [SigmaOS-sigmaos-repo-add](https://github.com/AaryanSinghChauhan09/SigmaOS-sigmaos-repo-add)
- [SigmaOS-reflector](https://github.com/AaryanSinghChauhan09/SigmaOS-reflector)
