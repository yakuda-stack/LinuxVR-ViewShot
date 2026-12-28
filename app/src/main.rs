mod app;
mod launch;
mod mirror;
mod needs;
mod notice;
mod pages;
mod prompt;
mod renderer;
#[cfg(test)]
mod shots;
mod texts;
mod theme;
mod tour;
mod tutorial;
mod ui;
mod wayvr;
mod welcome;

fn main() {
    app::run();
}
