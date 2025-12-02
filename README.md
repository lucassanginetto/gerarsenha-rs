# gerarsenha-rs

gerarsenha-rs is a simple command-line password generator written in Rust.
By default, it prints to standard output a random 16 character password, which may include majuscules, minuscules, numerals and symbols.
This is a rewrite of the [C version](https://github.com/lucassanginetto/gerarsenha).

## Installation

```sh
git clone https://github.com/lucassanginetto/gerarsenha-rs.git

cd gerarsenha-rs

cargo install --path .
```

## Usage

```sh
# Generate password with default options
gerarsenha

# Generate an 8 character password
gerarsenha --length=8
gerarsenha -l8

# Generate a password which contains only letters
gerarsenha --no-numerals --no-symbols
gerarsenha -ns

# Generate a 4 digit PIN
gerarsenha --no-majuscules --no-minuscules --no-symbols --length=4
gerarsenha -Mmsl4
```
