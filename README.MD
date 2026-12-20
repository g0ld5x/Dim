# DIM

**DIM (Directory IMproved)** is a  command line directory listing utility designed to provide a customizable and informative alternative to traditional directory listing tools.

> Currently under development.



### Requirements

- Rust
- Cargo

### Building from source

Clone the repository:

```bash
git clone https://github.com/USERNAME/dim.git
cd dim
```

Build the project:

```bash
cargo build --release
```

The executable will be located at:

```text
target/release/dim
```

You can optionally add the executable to your PATH.

## Usage

List the current directory:

```bash
dim
```

List a specific directory:

```bash
dim ./path/to/directory
```

### Command-line options

| Option            | Description                 |
| ----------------- | --------------------------- |
| `-h`, `--help`    | Display help information    |
| `-v`, `--version` | Display version information |

*More options will be added as development progresses.*

## Configuration

DIM will support user-defined configuration through a TOML configuration file.

Configuration options will be documented here once implemented.

## Contributing

Contributions, suggestions, and bug reports are welcome!

If you find a bug or have an idea for a new feature, feel free to open an issue.
This is my first project in Rust so be aware that the project might not be structured very well.

## License

This project is licensed under the MIT License. See the [LICENSE](LICENSE) file for details.
