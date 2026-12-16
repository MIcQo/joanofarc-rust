use anyhow::Result;
use joa_app::App;

#[allow(clippy::missing_const_for_fn)]
fn main() -> Result<()> {
    let app = App::new();
    app.run()
}
