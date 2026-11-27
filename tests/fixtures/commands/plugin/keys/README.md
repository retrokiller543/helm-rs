# Test-only OpenPGP keys

These keys sign and verify plugins in the real-helm tests. They protect nothing, are public on
purpose and must never be used for anything else. Each is RSA 2048 with no expiry, generated
in a throw-away `GNUPGHOME` with GnuPG 2.4:

```sh
gpg --batch --pinentry-mode loopback --passphrase '' \
    --quick-gen-key 'helm-rs test plain <plain@example.invalid>' rsa2048 sign never
gpg --batch --pinentry-mode loopback --passphrase 'test-passphrase' \
    --quick-gen-key 'helm-rs test locked <locked@example.invalid>' rsa2048 sign never
gpg --batch --pinentry-mode loopback --passphrase '' \
    --quick-gen-key 'helm-rs test stranger <stranger@example.invalid>' rsa2048 sign never
```

Helm reads the legacy (non-keybox) keyring format, so they were exported with:

```sh
gpg --export plain@example.invalid locked@example.invalid > pubring.gpg
gpg --export stranger@example.invalid > stranger-pubring.gpg
gpg --export-secret-keys plain@example.invalid > plain-secring.gpg
gpg --pinentry-mode loopback --passphrase test-passphrase \
    --export-secret-keys locked@example.invalid > locked-secring.gpg
```

| File | Content |
| --- | --- |
| `pubring.gpg` | public keys `plain` and `locked`; verifies what they signed |
| `stranger-pubring.gpg` | the public key of an unrelated signer; verification must fail with it |
| `plain-secring.gpg` | secret key `plain`, no passphrase |
| `locked-secring.gpg` | secret key `locked`, passphrase `test-passphrase` |
