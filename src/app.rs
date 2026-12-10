use macroquad::prelude::*;

/**
 * The basic entry point for a game.
 * 
 * # Example
 * ```
 * use rust_owl::{macroquad, app::App};
 * 
 * #[macroquad::main("Title")]
 * async fn main()
 * {
 *     let app = App::new();
 *     app.startGameLoop().await;
 * }
 * ```
 */ 
pub struct App;

impl App
{
    /**
     * Creates a new App with a given title.
     */
    pub fn new() -> Self
    {
        Self {}
    }

    pub async fn startGameLoop(&self)
    {
        loop
        {
            next_frame().await
        }
    }
}