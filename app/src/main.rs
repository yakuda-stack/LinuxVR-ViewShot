mod app;
mod launch;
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
mod ui;
mod welcome;

fn main() {
    app::run();
}
