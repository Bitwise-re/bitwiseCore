mod commands;

use std::env;

use serenity::async_trait;
use serenity::model::application::Interaction;
use serenity::model::gateway::Ready;
use serenity::model::id::GuildId;
use serenity::prelude::*;

// passed to serenity. serenity will call the functions (names are conventional) when needed
struct Handler;

#[async_trait]
impl EventHandler for Handler {
    // on received interaction
    async fn interaction_create(&self, ctx: Context, interaction: Interaction) {
        if let Interaction::Command(command) = interaction {
            match command.data.name.as_str() {
                "ping" => commands::ping::run(&ctx, &command).await,
                _ => 2,
            };
        }
    }

    // on established connection
    async fn ready(&self, ctx: Context, ready: Ready) {
        println!("{} is connected!", ready.user.name);

        // hardcoded guild_id in .env, this is only for developpement and multi-guild is to be
        // implemented later on
        let guild_id = GuildId::new(
            env::var("GUILD_ID")
                .expect("Expected GUILD_ID in environment")
                .parse()
                .expect("GUILD_ID must be an integer"),
        );

        let commands = guild_id.set_commands(&ctx.http, vec![
            commands::ping::register(), 
        ]).await;

        println!("Now live with the following arsenal : {commands:#?}");
    }
}

#[tokio::main]
async fn main() {
    // Load variables from .env into the environment, if the file is present.
    // Existing environment variables take precedence and are not overwritten.
    dotenvy::dotenv().ok();

    let token = env::var("DISCORD_TOKEN").expect("Expected a token in the environment");

    // setup client
    let mut client = Client::builder(token, GatewayIntents::empty())
        .event_handler(Handler)
        .await
        .expect("Error creating client");

    // start the client
    if let Err(why) = client.start().await {
        println!("Client error: {why:?}");
    }
}
