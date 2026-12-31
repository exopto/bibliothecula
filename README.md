# Bibliothecula
> [!IMPORTANT]
> This commit is not anywhere near ready for use and is simply for my own development. Please do not attempt to use the project for anything at all from this commit, including trusting what this repo claims about the project (except for copyright/font notices and the AI notice). Do not submit any issues unless there's a pressing copyright problem.

> [!NOTE]
> Please read [AIUSAGE.md](/AIUSAGE.md) for information on the use of generative AI in this project. In short, I (the owner of this project) use AI like a talking Stack Overflow and Google, and examine every line of code it generates before pasting and moifying it. **Contributors may use as much AI as they want, though I will carefully review each pull request and any LLM-generated *text* (not code) must be disclosed.**

A simple and lightweight ebook library & reader, written in Rust. Uses very minimal resource compared to other readers

[ADD BAR CHART SHOWING MEMORY USAGE]

Supports EPUB,

Copyright 2026 exopto. Licensed under MIT OR Apache-2.0.

## Installation
Requires the Rust toolchain (including `cargo`) installed. You can optionally download prebuilt binaries at <https://github.com/exopto/bibliothecula/releases/latest>.

**Install the latest commit to main**
```sh
cargo install --git https://github.com/exopto/bibliothecula/tree/main
```

**Docker-compose:**

## Usage
Help:
```
biblio --help
```

Run Bibliothecula:
```
biblio bibliothecula.db
```
## Credits
Inspired by Stump and Apple Books. This project was originally conceived after trying out Stump and expressing confusion at some of the design decisions of the project. So I combined Stump's vision of a lean Rust library with Apple's abstraction and simplicity.

Favicon generated with <https://favicon.io>.

## Todo
- Command "biblio"
- Arguments:
- -d database
    - By default set by env var