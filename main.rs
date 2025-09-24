use iced::{Element, Subscription, Theme, time, Task, Alignment};
use iced::widget::{Container, Button, Column, Text};
use std::time::Duration;

use reqwest::Client; //pull HTTP client
use serde_json::Value;

#[derive(Default)]
struct LeagueApp {
    gpm: f64,
    game_time: f64,
    total_gold: f64,
}

#[derive(Debug, Clone)]
enum Message {
    Update, //for button
    Tick, //for subscriptionf
    GoldPerMinute(f64, f64, f64), //(total_gold, gpm, game_time)
}

//update now returns iced::Task<Message>
fn update(app: &mut LeagueApp, message: Message) -> Task<Message> {
    match message {
        Message::Tick | Message::Update => { //either button press or subscription tick to spawn async task
            Task::future(async {
                let (total_gold, gpm, game_time) = fetch_gpm().await; //fetch data from local api
                Message::GoldPerMinute(total_gold, gpm, game_time)  //send data back to update function
            })
        }
        Message::GoldPerMinute(total_gold, gpm, game_time) => {    
            if game_time >= 100.0 {   //only update if game time is greater than 100 seconds to avoid early game inaccuracies
                app.total_gold = total_gold;
                app.gpm = gpm;
            }
            app.game_time = game_time;    
            Task::none() 
        }
    }
}

//5 seconds for every update before fetching again
fn subscription(_app: &LeagueApp) -> Subscription<Message> {
    time::every(Duration::from_secs(5)).map(|_| Message::Tick)
}

//prints to gui
fn view(app: &LeagueApp) -> Element<'_,Message> {
    Container::new(
        Column::new()
            .spacing(20)
            .padding(20)
            .push(Text::new("League Gold Tracker").size(30)) //title
            .push(Text::new(format!("Total Gold: {:.0}", app.total_gold))) 
            .push(Text::new(format!("Gold Per Minute: {:.2}", app.gpm))) 
            .push(Text::new(format!("Game Time: {}", format_time(app.game_time))))
            .push(
            if app.gpm < 300.0 {  //feedback for motivation based on gpm :)
                    Text::new("you're not doing very good :(")
                } else {
                    Text::new("you're not doing half bad :)")
                }
            )
            .push(Button::new(Text::new("Update")).on_press(Message::Update)) //manual update button
    )
    .align_x(Alignment::Center) 
    .align_y(Alignment::Center)
    .into()
}

//sets gui to dark theme
fn theme(_app: &LeagueApp) -> Theme {
    Theme::Dark
}

//pulls data from local api
async fn fetch_gpm() -> (f64, f64, f64) {
    let client = Client::builder()
        .danger_accept_invalid_certs(true)//accepts invalid certs from local api
        .build()
        .unwrap();

    if let Ok(resp) = client
        .get("https://127.0.0.1:2999/liveclientdata/allgamedata")//local api to pull data from current league game
        .send()
        .await
    {
        if let Ok(text) = resp.text().await {
            if let Ok(data) = serde_json::from_str::<Value>(&text) {  //parses json from local api 
                let total_gold = data["activePlayer"]["currentGold"].as_f64().unwrap_or(0.0); //active player is on local api so me - kdao18

                let game_time = data["gameData"]["gameTime"].as_f64().unwrap_or(1.0);
                let gpm = total_gold / (game_time / 60.0);
                return (total_gold, gpm, game_time);
            }
        }
    }

    (0.0, 0.0, 0.0) //return default values if fetch fails
}

//formats the time to show 01:00 instead of 60 seconds to represent in-game clock
fn format_time(seconds: f64) -> String {
    let total_seconds = seconds.floor() as u64;
    let minutes = total_seconds / 60;
    let secs = total_seconds % 60;
    format!("{:02}:{:02}", minutes, secs)
}
//main function to run app
pub fn main() -> iced::Result {
    iced::application("League Dashboard", update, view)
        .subscription(subscription)
        .theme(theme)
        .run()   // uses LeagueApp::default()
}
