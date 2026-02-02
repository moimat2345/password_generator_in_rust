<div align="center">

# Password Generator in Rust

A simple random password generator CLI tool written in Rust. It generates secure passwords using uppercase, lowercase, digits and special characters — with no third-party dependencies other than `rand`.

![Rust](https://img.shields.io/badge/Rust-1.70+-DEA584?style=for-the-badge&logo=rust&logoColor=white)
![CLI](https://img.shields.io/badge/CLI-Tool-4EAA25?style=for-the-badge&logo=gnubash&logoColor=white)
![License](https://img.shields.io/badge/License-MIT-FFD60A?style=for-the-badge)

</div>

> **[Lire en Francais](README.fr.md)**

---

## Features

- Generates random passwords between 12 and 30 characters
- Uses uppercase, lowercase, digits and special characters
- Generate multiple passwords at once

## How it works

The program uses the `rand` crate to generate randomness.

1. **Character pool** — A string of 69 characters (A-Z, a-z, 0-9 and special characters) is used as the character set. A random index is picked to select each character.
2. **Password length** — A random length between 12 and 30 is chosen for each password, ensuring a minimum level of complexity.
3. **Generation** — The program asks the user how many passwords to generate, then builds each one by concatenating random characters from the pool until the chosen length is reached.

## Prerequisites

- [Rust](https://www.rust-lang.org/tools/install)

## Usage

```bash
cargo run
```

The program will ask how many passwords you want to generate.

## Example

```
Combien de mots de passe voulez-vous generer ?
3

Generation de 3 mots de passe:

Password: aB3$kL9@mNpQ!xR
Password: Zt7&wE2#jYhU=vC+nR
Password: Kd5^qS8*fXoI-bG(mW4
```
