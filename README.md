Solana Calculator DApp

A simple decentralized calculator built using the Solana blockchain and Anchor framework.
This project demonstrates how to create, deploy, and interact with a basic smart contract on Solana for performing arithmetic operations like addition, subtraction, multiplication, and division.

Overview

The Solana Calculator DApp allows users to:

-Create a calculator account on the Solana blockchain.
-Perform basic mathematical operations (Add, Subtract, Multiply, Divide).
-View the stored results directly on-chain.

This project is ideal for beginners learning Solana smart contract development using Rust, Anchor, and TypeScript for testing.

Tech Stack:

1] Blockchain- Solana
2] Smart Contract Language- Rust
3] Framework- Anchor
4] Testing- TypeScript (Mocha, Chai)
5] Client Library- @coral-xyz/anchor

Project Structure

calculatordapp/
│
├── programs/
│   └── calculatordapp/
│       └── src/lib.rs        # Smart contract (on-chain program)
│
├── tests/
│   └── calculatordapp.ts     # Client-side test using Anchor framework
│
├── Anchor.toml               # Anchor configuration file
├── Cargo.toml                # Rust dependencies and project settings
└── package.json              # Node dependencies for testing

Smart Contract Functions:

1. create(init_message: String)
Initializes a new calculator account and stores a greeting message.

2. add(num1: i64, num2: i64)
Performs addition and stores the result on-chain.

3. subtract(num1: i64, num2: i64)
Performs subtraction and stores the result.

4. multiply(num1: i64, num2: i64)
Performs multiplication and stores the result.

5. divide(num1: i64, num2: i64)
Performs division and stores the result and remainder.

Testing the Program:

Run the test suite using Anchor:
anchor test

This will:

-Deploy the program locally
-Execute all arithmetic operations
-Validate outputs through Mocha and Chai assertions

Example Output:

{ greeting: 'welcome to solana', result: <BN: 0>, remainder: <BN: 0> }
✔ Creates a calculator
✔ Adds two numbers
✔ Subtracts two numbers
✔ Multiplies two numbers
✔ Divides two numbers

Learning Outcome:

Through this project, you’ll learn:
-How to write Solana smart contracts using Rust and Anchor.
-How to interact with Solana programs using TypeScript.
-How on-chain state management works in decentralized applications.

