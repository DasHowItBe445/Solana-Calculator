use anchor_lang::prelude::*;

declare_id!("57Km94yHfFQmkiHNXHibmioqcCTmLAT4Mg4coW1CZSKi");

#[program]
pub mod calculatordapp {
    use super::*;

    // Initialize the calculator account with a greeting message
    pub fn create(ctx: Context<Create>, init_message: String) -> Result<()> {
        let calculator = &mut ctx.accounts.calculator;
        calculator.greeting = init_message;
        Ok(())
    }

    // Addition operation
    pub fn add(ctx: Context<Operate>, num1: i64, num2: i64) -> Result<()> {
        let calculator = &mut ctx.accounts.calculator;
        calculator.result = num1 + num2;
        Ok(())
    }

    // Subtraction operation
    pub fn subtract(ctx: Context<Operate>, num1: i64, num2: i64) -> Result<()> {
        let calculator = &mut ctx.accounts.calculator;
        calculator.result = num1 - num2;
        Ok(())
    }

    // Multiplication operation
    pub fn multiply(ctx: Context<Operate>, num1: i64, num2: i64) -> Result<()> {
        let calculator = &mut ctx.accounts.calculator;
        calculator.result = num1 * num2;
        Ok(())
    }

    // Division operation
    pub fn divide(ctx: Context<Operate>, num1: i64, num2: i64) -> Result<()> {
        let calculator = &mut ctx.accounts.calculator;

        // Prevent division by zero
        require!(num2 != 0, CalculatorError::DivisionByZero);

        calculator.result = num1 / num2;
        calculator.remainder = num1 % num2;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Create<'info> {
    #[account(init, payer = user, space = 9000)]
    pub calculator: Account<'info, Calculator>,
    #[account(mut)]
    pub user: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Operate<'info> {
    #[account(mut)]
    pub calculator: Account<'info, Calculator>,
    pub system_program: Program<'info, System>,
}

#[account]
pub struct Calculator {
    pub greeting: String,
    pub result: i64,
    pub remainder: i64,
}

#[error_code]
pub enum CalculatorError {
    #[msg("Division by zero is not allowed.")]
    DivisionByZero,
}
