- Cargo

# RegiX

A native Windows Registry editor built with Rust and egui.

# 🔴 Warning!

## This is not a replacement for the original Regedit.

## About

RegiX is a lightweight Windows Registry editor designed to provide a simple and convenient interface for browsing and managing the Windows Registry.

The application is written in Rust and uses egui for its graphical interface.

## Features

### Registry Management
- Browse Windows Registry hives.
- Navigate through registry keys and subkeys.
- View registry values and their data.
- Create new registry keys.
- Delete registry keys.
- Rename registry keys.
- Copy registry key names.

### Registry Values
Supported value types:
- REG_SZ (String)
- REG_BINARY (Binary)
- REG_DWORD (32-bit integer)
- REG_QWORD (64-bit integer)
- REG_MULTI_SZ (Multi-String)
- REG_EXPAND_SZ (Expandable String)

Additional operations:
- Create values.
- Edit values.
- Delete values.
- Rename values.
- Copy value names.
- Edit binary data using hexadecimal format.

### Search
- Search for registry keys.
- Search for registry values.
- Search through value data.
- Navigate to search results.

### Import and Export
- Export registry keys.
- Export registry trees.
- Save registry data in `.reg` format.

### Security
- View registry key permissions.
- Manage permissions when allowed by Windows.
- Protect critical system registry locations from destructive operations.
- Respect Windows access restrictions.

### Interface
- Native Windows application.
- Resizable registry navigation panel.
- Scrollable subkey and value lists.
- Help menu.
- About RegiX dialog.
- Custom application icon.

## Technology Stack

- Language: Rust
- Edition: Rust 2021
- GUI: egui
- Framework: eframe 0.29
- Windows API: windows-sys 0.59

## Requirements

- Windows 10 or Windows 11.
- Rust toolchain.
- Cargo.

## Building

Clone the repository:

```bash
git clone https://github.com/DonateTeamDev/RegiX.git
cd RegiX
```

Build the application:

```bash
cargo build --release
```

On Windows:

```cmd
build
```

Run the application:

```bash
cargo run
```

The executable will be located at:

```text
build\regix.exe
```

## Project Structure

```text
RegiX/
├── assets/
│   └── regix.ico
├── src/
│   ├── main.rs
│   └── registry.rs
├── build/
|	└── RegiX.exe
├── Cargo.toml
├── Cargo.lock
├── build.rs
└── README.md
```

## Safety

Registry modifications can affect Windows and installed applications.

RegiX is designed to respect Windows security permissions and prevent destructive operations on protected system locations.

Always be careful when modifying registry data.

Creating a registry backup before making significant changes is recommended.

## Version

Current version: **0.1.0**

## License

This project is licensed under the MIT License.
