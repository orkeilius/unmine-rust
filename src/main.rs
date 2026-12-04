use log::info;

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    env_logger::init();

    #[cfg(feature = "profile")]
    let _puffin_server = {
        puffin::set_scopes_on(true);
        let addr = format!("127.0.0.1:{}", puffin_http::DEFAULT_PORT);
        let server = puffin_http::Server::new(&addr).expect("puffin failed to start");
        info!("puffin: serving on {addr} — run `puffin_viewer`");
        server
    };

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 720.0])
            .with_title("Unmine"),
        ..Default::default()
    };

    eframe::run_native(
        "Unmine",
        options,
        Box::new(|cc| Ok(Box::new(unmine_rs::UnmineApp::new(cc)))),
    )
}

#[cfg(target_arch = "wasm32")]
fn main() {
    use wasm_bindgen::JsCast as _;

    eframe::WebLogger::init(log::LevelFilter::Debug).ok();

    wasm_bindgen_futures::spawn_local(async {
        let document = web_sys::window()
            .expect("no window")
            .document()
            .expect("no document");
        let canvas = document
            .get_element_by_id("the_canvas_id")
            .expect("missing #the_canvas_id")
            .dyn_into::<web_sys::HtmlCanvasElement>()
            .expect("#the_canvas_id is not a canvas");

        // The runner must live for as long as the web app is running.
        let runner = Box::leak(Box::new(eframe::WebRunner::new()));

        if let Err(error) = runner
            .start(
                canvas,
                eframe::WebOptions::default(),
                Box::new(|cc| Ok(Box::new(unmine_rs::UnmineApp::new(cc)))),
            )
            .await
        {
            log::error!("failed to start eframe: {error:?}");
            return;
        }

        if let Some(loading_text) = document.get_element_by_id("loading_text") {
            loading_text.remove();
        }
    });
}
