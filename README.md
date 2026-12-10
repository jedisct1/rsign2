# rsign2

A Rust implementation of [Minisign](https://jedisct1.github.io/minisign/), with post-quantum SLH-DSA signatures as well as Ed25519 signatures.

All signatures produced by `rsign` can be verified with `minisign` and `minizign`, and vice versa.

In Rust, Ed25519 signatures can also be verified with the [minisign-verify](https://docs.rs/minisign-verify) crate.

`rsign2` was originally a fork of [`rsign`](https://docs.rs/crate/rsign/), originally written by Daniel Rangel.

## API documentation

`rsign2` is only a command-line tool. It relies on the Minisign crate for all cryptographic operations, which can also be embedded in any application:

[API documentation on docs.rs](https://docs.rs/minisign)

## Usage

### Generating a key pair

```sh
rsign generate
```

Generates a new SLH-DSA key pair.

SLH-DSA (SLH-DSA-SHA2-128s) is a post-quantum signature scheme, at the cost of much larger signatures: a signature file is about 10 KB, instead of about 300 bytes with Ed25519.

The public key is stored in `rsign2.pub` by default, and the secret key is written to `~/.rsign/rsign2.key`.

You can change the default paths with `-p` and `-s` respectively.

Use `-E` (`--ed25519`) to create an Ed25519 key pair instead.

It is stored in `rsign.pub` and `~/.rsign/rsign.key` by default, so both key pairs can live side by side.

Use `-W` to create a key without a password, or `--unencrypted` to store the secret key without any encryption at all (useful for CI pipelines).

Use `-f` to overwrite an existing key pair.

### Signing

```sh
rsign sign myfile.txt
```

Sign `myfile.txt` with your secret key.

By default, the signature is written to `myfile.txt.minisig2`, or to `myfile.txt.minisig` with an Ed25519 key.
Files are prehashed automatically, so there is no size limit.

`~/.rsign/rsign2.key` is used by default, or `~/.rsign/rsign.key` if `rsign2.key` doesn't exist.
If you have both, add `-E` to sign with `rsign.key` instead:

```sh
rsign sign -E myfile.txt
```

To sign with a key stored elsewhere, of either type, use `-s` instead.

You can add a signed trusted comment with:

```sh
rsign sign myfile.txt -t "my trusted comment"
```

### Verifying

```sh
rsign verify myfile.txt -p rsign2.pub
```

Or use a public key string directly:

```sh
rsign verify myfile.txt -P <public key string>
```

Without `-p` or `-P`, `rsign2.pub` is read from the current directory, or `rsign.pub` if it is the only one there.

By default, the signature is read from `myfile.txt.minisig2` with an SLH-DSA key, and from `myfile.txt.minisig` with an Ed25519 key.
If both public keys are there, verify an Ed25519 signature with:

```sh
rsign verify myfile.txt -p rsign.pub
```

If the signature file isn't at the default path for the key, use `-x`:

```sh
rsign verify myfile.txt -P <public key string> -x mysignature.file
```

Use `-q` for quiet mode (no output on success), or `-o` to output the file content after successful verification.

### Full help

```text
Usage: rsign [COMMAND]

Commands:
  generate  Generate public and private keys
  verify    Verify a signed file with a given public key
  sign      Sign a file with a given private key
  help      Print this message or the help of the given subcommand(s)

Options:
  -h, --help     Print help
  -V, --version  Print version
```
