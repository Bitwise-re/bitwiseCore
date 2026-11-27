use serenity::builder::{CreateCommand, CreateInteractionResponse, CreateInteractionResponseMessage};
use serenity::model::application::CommandInteraction;
use serenity::prelude::*;

// executes on interaction received named ping. returns an int : 
// 0 if ok
// 1 if error
pub async fn run(ctx: &Context, interaction: &CommandInteraction) -> i32 {
    let message = CreateInteractionResponseMessage::new().content("Pong");
    let response = CreateInteractionResponse::Message(message);

    if let Err(why) = interaction.create_response(&ctx.http, response).await {
        println!("Cannot respond to slash command: {why}");
        return 1;
    }

    0
}

// builds the command
pub fn register() -> CreateCommand {
    CreateCommand::new("ping").description("Replies with pong")
}
