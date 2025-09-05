# Installation Guide for DupKiller

## Prerequisites

### Install Rust

1. **Download Rust**: Go to https://rustup.rs/
2. **Run the installer**: Download and run `rustup-init.exe` for Windows
3. **Follow the prompts**: Accept the default installation
4. **Restart your terminal**: Close and reopen your command prompt/PowerShell
5. **Verify installation**: Run `cargo --version` to confirm Rust is installed

### Alternative: Install via Chocolatey (Windows)

If you have Chocolatey installed:
```powershell
choco install rust
```

### Alternative: Install via Scoop (Windows)

If you have Scoop installed:
```powershell
scoop install rust
```

## Building DupKiller

Once Rust is installed:

1. **Navigate to the project directory**:
   ```cmd
   cd c:\ckt_web\dupkiller
   ```

2. **Build the project**:
   ```cmd
   cargo build --release
   ```
   Or use the provided script:
   ```cmd
   build.bat
   ```

3. **Run the application**:
   ```cmd
   cargo run --release
   ```
   Or use the provided script:
   ```cmd
   run.bat
   ```

## Troubleshooting

### Common Issues

1. **"cargo is not recognized"**: Rust is not installed or not in PATH
   - Solution: Install Rust using the steps above
   - Restart your terminal after installation

2. **Build errors**: Missing dependencies
   - Solution: Run `cargo update` to update dependencies

3. **Permission errors**: Antivirus blocking compilation
   - Solution: Add the project folder to antivirus exclusions

### System Requirements

- **Windows**: Windows 7 or later
- **Memory**: At least 2GB RAM (4GB+ recommended for large file sets)
- **Disk Space**: 100MB for the application, plus space for temporary files during scanning

### Performance Tips

- **SSD recommended**: For faster file scanning
- **Multiple cores**: The application uses parallel processing for better performance
- **Available RAM**: More RAM allows for processing larger file sets efficiently

## Development

For development work:

1. **Install Rust with additional components**:
   ```cmd
   rustup component add clippy rustfmt
   ```

2. **Run tests**:
   ```cmd
   cargo test
   ```

3. **Format code**:
   ```cmd
   cargo fmt
   ```

4. **Lint code**:
   ```cmd
   cargo clippy
   ```
