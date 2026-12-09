use macroquad::{miniquad::conf::{Icon, Platform}, prelude::*};
use super::App;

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
    pub fn new(title: &str) -> Self
    {
        Self
        {
            windowTitle: title.to_owned(),
            windowWidth: 800,
            windowHeight: 600,
            highDpi: false,
            fullscreen: false,
            sampleCount: 1,
            windowResizable: false,
            icon: None,
            platform: Platform::default()
        }
    }

    pub fn sWindowSize(mut self, width: i32, height: i32) -> Self
    {
        self.windowWidth = width;
        self.windowHeight = height;
        self
    }

    pub fn set_window_size(self, width: i32, height: i32) -> Self
    {
        self.sWindowSize(width, height)
    }

    pub fn sHighDpi(mut self, highDpi: bool) -> Self
    {
        self.highDpi = highDpi;
        self
    }

    pub fn set_high_dpi(self, highDpi: bool) -> Self
    {
        self.sHighDpi(highDpi)
    }

    pub fn sFullscreen(mut self, fullscreen: bool) -> Self
    {
        self.fullscreen = fullscreen;
        self
    }

    pub fn set_fullscreen(self, fullscreen: bool) -> Self
    {
        self.sFullscreen(fullscreen)
    }

    pub fn sSampleCount(mut self, sampleCount: i32) -> Self
    {
        self.sampleCount = sampleCount;
        self
    }

    pub fn set_sample_count(self, sampleCount: i32) -> Self
    {
        self.sSampleCount(sampleCount)
    }

    pub fn sWindowResizable(mut self, windowResizable: bool) -> Self
    {
        self.windowResizable = windowResizable;
        self
    }

    pub fn set_window_resizable(self, windowResizable: bool) -> Self
    {
        self.sWindowResizable(windowResizable)
    }

    pub fn sIcon(mut self, icon: Option<Icon>) -> Self
    {
        self.icon = icon;
        self
    }

    pub fn set_icon(self, icon: Option<Icon>) -> Self
    {
        self.sIcon(icon)
    }

    pub fn sPlatform(mut self, platform: Platform) -> Self
    {
        self.platform = platform;
        self
    }

    pub fn set_platform(self, platform: Platform) -> Self
    {
        self.sPlatform(platform)
    }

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