use macroquad::{prelude::*, Window};

use super::newEx::NewEx;

pub struct App
{
    pub(super) windowConf: Conf
}

impl App
{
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

    pub fn newEx(title: &str) -> NewEx
    {
        NewEx::new(title)
    }

    pub fn runManualLoop(self, future: impl Future<Output = ()> + 'static)
    {
        Window::from_config(self.windowConf, future);
    }
}