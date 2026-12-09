use macroquad::{miniquad::conf::{Icon, Platform}, prelude::*};
use super::App;

/**
 * Used to allow for method chaining for easier construction of the App struct.
 */
pub struct NewEx
{
    windowTitle: String,
    windowWidth: i32,
    windowHeight: i32,
    highDpi: bool,
    fullscreen: bool,
    sampleCount: i32,
    windowResizable: bool,
    icon: Option<Icon>,
    platform: Platform
}

impl NewEx
{
    /**
     * Constructor for the object. Sets the title, and then sets the rest of the fields to their defaults.
     */
    pub fn new(title: &str) -> Self
    {
        Self
        {
            windowTitle: title.to_owned(),
            windowWidth: 800,
            windowHeight: 800,
            highDpi: false,
            fullscreen: false,
            sampleCount: 1,
            windowResizable: false,
            icon: None,
            platform: Platform::default()
        }
    }

    /**
     * Sets the window size using a width and height parameter.
     */
    pub fn sWindowSize(mut self, width: i32, height: i32) -> Self
    {
        self.windowWidth = width;
        self.windowHeight = height;
        self
    }

    /**
     * Sets whether the window uses high dpi.
     */
    pub fn sHighDpi(mut self, highDpi: bool) -> Self
    {
        self.highDpi = highDpi;
        self
    }

    pub fn set_high_dpi(self, highDpi: bool) -> Self
    {
        self.sHighDpi(highDpi)
    }

    /**
     * Sets whether the window starts in full screen.
     */
    pub fn sFullscreen(mut self, fullscreen: bool) -> Self
    {
        self.fullscreen = fullscreen;
        self
    }

    /**
     * Sets the sample count for the window.
     */
    pub fn sSampleCount(mut self, sampleCount: i32) -> Self
    {
        self.sampleCount = sampleCount;
        self
    }

    /**
     * Sets whether the window is resizable.
     */
    pub fn sWindowResizable(mut self, windowResizable: bool) -> Self
    {
        self.windowResizable = windowResizable;
        self
    }

    /**
     * Sets the icon for the app. If no icon, supply `None` to the parameter.
     */
    pub fn sIcon(mut self, icon: Option<Icon>) -> Self
    {
        self.icon = icon;
        self
    }

    /**
     * Sets the platform for the app.
     */
    pub fn sPlatform(mut self, platform: Platform) -> Self
    {
        self.platform = platform;
        self
    }

    /**
     * Creates the `App` based on the values inside of `self`
     */
    pub fn done(self) -> App
    {
        App
        {
            windowConf: Conf
            {
                window_title: self.windowTitle,
                window_height: self.windowHeight,
                window_width: self.windowWidth,
                high_dpi: self.highDpi,
                fullscreen: self.fullscreen,
                sample_count: self.sampleCount,
                window_resizable: self.windowResizable,
                icon: self.icon,
                platform: self.platform
            }
        }
    }
}