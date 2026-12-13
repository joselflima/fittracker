use loco_rs::prelude::*;
use std::io::{self, Write};

use crate::models::users;

pub struct UserCreate;

#[async_trait]
impl Task for UserCreate {
    fn task(&self) -> TaskInfo {
        TaskInfo {
            name: "create_user".into(),
            detail: "Criar uma conta pessoal por terminal".into(),
        }
    }

    async fn run(&self, ctx: &AppContext, _vars: &task::Vars) -> Result<()> {
        print!("E-mail: ");
        io::stdout().flush()?;
        let mut email = String::new();
        io::stdin().read_line(&mut email)?;
        let password = rpassword::prompt_password("Senha (mínimo de 12 caracteres): ")?;
        let confirmation = rpassword::prompt_password("Confirme a senha: ")?;
        if password != confirmation {
            return Err(Error::string("As senhas devem coincidir."));
        }
        users::Model::create(&ctx.db, &email, &password).await?;
        println!("Conta criada.");
        Ok(())
    }
}
