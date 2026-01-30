# Learning Rust -> Straight from the docs

================================================================================

Rust Book: https://doc.rust-lang.org/book/

================================================================================

_Learned Rust on Linux(Ubuntu 24), so installation and other things might differ._

=================================================================================

## Basic Commands

Installation

```bash
$ curl --proto '=https' --tlsv1.2 https://sh.rustup.rs -sSf | sh
```

> Make sure to install gcc compiler and restart terminal for env variables to take effect.

```bash
$ rustc --version
```

## File Structure

```markdown
📦learning_rust
┣ 📂hello_cargo
┃ ┣ 📂src <!--Main Source Folder-->
┃ ┃ ┗ 📜main.rs <!--Source Code files-->
┃ ┣ 📂target <!--Build Output Folder-->
┃ ┃ ┣ 📂debug
┃ ┃ ┃ ┣ 📂.fingerprint <!--no idea-->
┃ ┃ ┃ ┣ 📂build <!--Build Directory-->
┃ ┃ ┃ ┣ 📂deps <!--probably like, dependacies?-->
┃ ┃ ┃ ┃ ┣ 📜hello_cargo-f14f03aed700b3e0
┃ ┃ ┃ ┃ ┗ 📜hello_cargo-f14f03aed700b3e0.d
┃ ┃ ┃ ┣ 📂examples <!--Nah, idk what it is-->
┃ ┃ ┃ ┣ 📂incremental <!--Im as clueless as you are bro-->
┃ ┃ ┃ ┃ ┗ 📂hello_cargo-3lhhctoq171vh
┃ ┃ ┃ ┣ 📜.cargo-lock
┃ ┃ ┃ ┣ 📜hello_cargo <!--compiled binary-->
┃ ┃ ┃ ┗ 📜hello_cargo.d
┃ ┃ ┣ 📜.rustc_info.json
┃ ┃ ┗ 📜CACHEDIR.TAG
┃ ┣ 📜Cargo.lock <!--Packages lock file for final build-->
┃ ┗ 📜Cargo.toml <!--Packages file, kinda like package.json/composer.json-->
┣ 📜Readme.md <!--Readme-->
┣ 📜main <!--Binary of main.rs, outputs hello world-->
┗ 📜main.rs <!--Nothing to watch here other than a simple hello world-->
```

=================================================================================
