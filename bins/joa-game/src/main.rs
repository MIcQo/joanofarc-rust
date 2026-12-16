use anyhow::Result;
use joa_app::App;

fn main() -> Result<()> {
    let app = App::new();
    app.run()
}
