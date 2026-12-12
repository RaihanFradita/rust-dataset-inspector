

# Rust Dataset Inspector

A lightweight command-line tool built with Rust to inspect dataset information and evaluate basic data quality before machine learning workflows.

## Overview

**Rust Dataset Inspector** is a beginner-friendly project developed to explore Rust programming while building a practical utility for dataset inspection.

The application currently displays dataset metadata, checks basic data quality indicators, and classifies records into predefined groups.

This project is part of my journey to learn Rust and strengthen my programming fundamentals for AI Engineering.

## Features

- Display project and dataset information.
- Show total records and columns.
- Track missing values and missing records.
- Calculate the number of valid records.
- Evaluate basic dataset quality status.
- Classify records into predefined groups.
- Simple command-line interface.

## Tech Stack

| Technology | Purpose |
|---|---|
| Rust | Main programming language |
| Cargo | Project management and build tool |
| CSV | Dataset format |

## Project Structure

```text
rust-dataset-inspector/
├── Cargo.toml
├── Cargo.lock
├── README.md
├── .gitignore
├── data/
│   └── student.csv
└── src/
    └── main.rs
```

## Getting Started

### Prerequisites

Make sure you have installed:

- [Rust](https://www.rust-lang.org/tools/install)
- Cargo (included with Rust installation)
- Git

Verify your installation:

```bash
rustc --version
cargo --version
```

### Installation

Clone this repository:

```bash
git clone https://github.com/RaihanFradita/rust-dataset-inspector.git
```

Navigate to the project directory:

```bash
cd rust-dataset-inspector
```

### Run the Application

Execute the application using Cargo:

```bash
cargo run
```

Build the project:

```bash
cargo build
```

Run tests:

```bash
cargo test
```

## Example Output

```text
Status: Dataset Clean
==========================
     DATASET INSPECTOR
==========================
Project Name: rust-dataset-inspector
Developer: Raihan Fradita
Version: 0.1.0
Language: Rust

--------------------------
Dataset Name: student.csv
Total Records: 10
Total Columns: 5
Missing Values: 0
Missing Records: 0
Valid Records: 10

--------------------------
Record Classification:
Record 1: Group A
Record 2: Group A
Record 3: Group A
Record 4: Group A
Record 5: Group A
Record 6: Group B
Record 7: Group B
Record 8: Group B
Record 9: Group B
Record 10: Group B

==========================
Dataset is clean!
Application is running...
```

*Note: The example output reflects the current sample dataset and the initial implementation.*

## Learning Objectives

This project is designed to practice fundamental Rust concepts:

- Variables and data types.
- Mutability and shadowing.
- Arithmetic and comparison operators.
- Conditional statements (`if`, `else if`, `else`).
- Loops (`for`, `while`, `loop`).
- Functions and modular programming.
- Ownership and borrowing.
- Collections and structs.
- File and CSV processing.

## Roadmap

- [x] Initialize Rust project.
- [x] Create basic CLI output.
- [x] Implement basic dataset metadata.
- [x] Implement conditional logic.
- [x] Implement record classification.
- [ ] Refactor code into reusable functions.
- [ ] Implement ownership and borrowing concepts.
- [ ] Add structs and collections.
- [ ] Read CSV files dynamically.
- [ ] Detect missing values automatically.
- [ ] Generate dataset quality reports.
- [ ] Add error handling.
- [ ] Support JSON datasets.

## Project Goals

The long-term goal is to evolve this project into a lightweight dataset inspection utility that can help identify basic data quality issues before datasets are used in machine learning pipelines.

## Author

**Raihan Fradita**

- GitHub: [@RaihanFradita](https://github.com/RaihanFradita)

---

*Built with Rust as part of my journey toward becoming an AI Engineer.*

