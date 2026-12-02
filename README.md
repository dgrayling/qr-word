# qr

Prints a QR code for some text straight into the terminal, so you can scan it with your phone.

```sh
qr https://example.com
echo "some text" | qr
qr --invert hello         # for light-background terminals
qr --ecc H hello          # error correction: L, M (default), Q or H
```

## Install

Download `qr` from the [latest release](../../releases/latest), or build it:

```sh
cargo install --path .
```

## License

Copyright © 2026 Daniel Grayling. All rights reserved. This is proprietary software: see [LICENSE](LICENSE). It is provided as is, without warranty, and the author accepts no liability for its use.
