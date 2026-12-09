use macroquad::{prelude::*, Window};

use super::newEx::NewEx;

/**
 * The basic entry point for a game.
 * 
 * # Example
 * ```
 * use rust_owl::{macroquad::prelude::*, app::App};
 * 
 * fn main()
 * {
 *     let app = App::new("App Name");
 *     app.runManualLoop(entryPoint());
 * }
 * 
 * async fn entryPoint()
 * {
 *     loop
 *     {
 *         //macroquad game elements
 *         next_frame().await
 *     }
 * }
 * ```
 */ 
pub struct App
{
    pub(super) windowConf: Conf
}

impl App
{
    /**
     * Creates a new App with a given title.
     */
    pub fn new(title: &str) -> Self
    {
        Self 
        { 
            windowConf: Conf 
            { 
                window_title: title.to_owned(), 
                ..Default::default()
            }
        }
    }

    /**
     * Creates a new app using an Ex struct that allows you to set the values of app by chaining methods.
     * 
     * # Example
     * ```
     * use rust_owl::app::App;
     * 
     * fn main()
     * {
     *     let app = App::newEx("app title").sWindowSize(800, 800).done();
     * }
     * ```
     */
    pub fn newEx(title: &str) -> NewEx
    {
        NewEx::new(title)
    }

    /**
     * Creates a macroquad window using your async function supplied as the parameter.
     * 
     * # Example
     * ```
     * use rust_owl::{macroquad::prelude::*, app::App};
     * 
     * fn main()
     * {
     *     let app = App::new("App Name");
     *     app.runManualLoop(entryPoint());
     * }
     * 
     * async fn entryPoint()
     * {
     *     loop
     *     {
     *         //macroquad game elements
     *         next_frame().await
     *     }
     * }
     * ```
     */
    pub fn runManualLoop(self, future: impl Future<Output = ()> + 'static)
    {
        Window::from_config(self.windowConf, future);
    }
}