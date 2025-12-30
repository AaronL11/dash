use std::{fs::File, io::BufWriter};

use env_logger::{self, Env};
use iced::{
    self, Element, Font, Length, Pixels, Theme,
    alignment::{Horizontal, Vertical},
    font::Family,
    widget::{column, container, row, text, text_input},
};
use log::info;

#[derive(Debug, Clone)]
enum Message {
    // Enter_Market,
    StockInputted(String),
    StockSubmit,
}

#[derive(Debug, Default, Clone)]
struct DashBoard {
    menu: Menu,
    // active_stock: Stock,
    input_content: String,
}

#[derive(Debug, Default, Clone, Copy)]
enum Menu {
    #[default]
    MainMenu,
    StockView,
}

impl DashBoard {
    fn update(&mut self, msg: Message) {
        match msg {
            Message::StockInputted(stock) => {
                self.input_content = stock;
            }
            Message::StockSubmit => (),
        }
    }

    fn view(&self) -> Element<'_, Message> {
        match self.menu {
            Menu::MainMenu => {
                let page = column![
                    text("Trading Dashboard").size(56),
                    text_input("Input a stock", self.input_content.as_str())
                        .size(20)
                        .width(Length::Fixed(400.))
                        .icon(text_input::Icon {
                            font: Font::DEFAULT,
                            code_point: '📈',
                            size: None,
                            spacing: 10.,
                            side: text_input::Side::Left,
                        })
                        .on_input(Message::StockInputted)
                        .on_submit(Message::StockSubmit),
                ]
                .spacing(100)
                .align_x(Horizontal::Center);
                // page.into()
                container(page)
                    .align_x(Horizontal::Center)
                    .center_y(500)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .into()

                // unimplemented!()
            }
            Menu::StockView => {
                unimplemented!()
            }
        }
    }

    fn theme(&self) -> Theme {
        Theme::TokyoNightStorm
    }
}

fn main() -> anyhow::Result<()> {
    let log_file = File::create("log.txt")?;
    let log_file = BufWriter::new(log_file);
    env_logger::Builder::from_env(Env::default().default_filter_or("info"))
        .target(env_logger::Target::Pipe(Box::new(log_file)))
        .init();
    info!("Launching Trading Dashboard");
    iced::application(DashBoard::default, DashBoard::update, DashBoard::view)
        .theme(DashBoard::theme)
        .run()?;
    Ok(())
}
