# upload-server

A simple HTTP file upload server written in Rust using `actix-web`.

## Features

- Web form at `/` for uploading files
- `POST /upload` multipart endpoint (up to 5GB per file)
- Automatic filename sanitization
- Configurable host, port, and upload directory

## Usage

### Run with Cargo

```bash
upload-server --host 127.0.0.1 --port 8080 --path ./uploads
```

### Install

```bash
cargo install upload-server
```

### Build

```bash
cargo build --release
./target/release/upload-server --host 0.0.0.0 --port 8080 --path ./uploads
```

### Options

| Flag | Default | Description |
| --- | --- | --- |
| `--host` | `127.0.0.1` | Host address to bind |
| `--port` | `8080` | Port to listen on |
| `--path` | `.` | Directory where uploaded files are saved |

## License

MIT
