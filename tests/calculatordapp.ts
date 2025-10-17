import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Calculatordapp } from "../target/types/calculatordapp";
import { assert } from "chai";

describe("calculatordapp", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);
  
  const calculator = anchor.web3.Keypair.generate();
  const program = anchor.workspace.calculatordapp;

  it("Creates a calculator", async () => {
    await program.rpc.create("welcome to solana",{
      accounts: {
        calculator: calculator.publicKey,
        user: provider.wallet.publicKey, 
        systemProgram: anchor.web3.SystemProgram.programId
      },
      signers: [calculator]
    });
    const account = await program.account.calculator.fetch(calculator.publicKey);
    console.log(account);
    assert.ok(account.greeting=== "welcome to solana");

  });
  it("Adds two numbers", async () => {
    await program.rpc.add(new anchor.BN(2), new anchor.BN(3), {
      accounts: {
        calculator: calculator.publicKey,
        user: provider.wallet.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
      }
    });
    const account = await program.account.calculator.fetch(calculator.publicKey);
    console.log(account);
    assert.ok(account.result.eq(new anchor.BN(5)));
  })
});
