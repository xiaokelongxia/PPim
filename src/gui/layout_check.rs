//! Native layout regression runner, compiled only with `gui-layout-check`.
use super::*;
use serde_json::json;

pub(super) fn run(app: App, frame: Frame, notebook: Notebook, handles: UiHandles) {
    let output = std::env::var("PPIM_LAYOUT_OUTPUT").expect("PPIM_LAYOUT_OUTPUT is required");
    set_status_panel(
        &handles.service_status,
        "运行中",
        "标准连接：监听 127.0.0.1:3847",
        StateTone::Ok,
    );
    for panel in [
        &handles.codex_status,
        &handles.vscode_status,
        &handles.cli_status,
    ] {
        set_status_panel(panel, "未连接", "", StateTone::Muted);
    }
    for row in [
        &handles.im_status.feishu,
        &handles.im_status.telegram,
        &handles.im_status.wechat,
        &handles.im_status.wecom,
    ] {
        set_im_channel_row(
            row,
            "未连接",
            "添加聊天机器人后，即可远程发起任务并查看任务进度。",
            StateTone::Muted,
        );
    }
    handles.service_settings_button.show(true);
    layout::relayout_ancestors(&handles.service_status.panel);
    handles.root.fit_inside();
    let mut labels = vec![];
    for panel in [
        &handles.codex_status,
        &handles.vscode_status,
        &handles.cli_status,
        &handles.service_status,
    ] {
        labels.extend([panel.title, panel.state, panel.detail]);
    }
    for row in [
        &handles.im_status.feishu,
        &handles.im_status.telegram,
        &handles.im_status.wechat,
        &handles.im_status.wecom,
    ] {
        labels.extend([row.name, row.state, row.detail]);
    }
    let cases = [(1180, 760), (900, 560), (680, 360)];
    frame.set_min_size(Size::new(1, 1));
    frame.set_size(frame.from_dip(Size::new(cases[0].0, cases[0].1)));
    frame.centre();
    frame.show(true);
    let results = Rc::new(RefCell::new(Vec::new()));
    let step = Rc::new(Cell::new(0usize));
    let timer_store: FrameTimerStore = Rc::new(RefCell::new(None));
    let timer = Timer::new(&frame);
    let timer_ref = timer_store.clone();
    timer.on_tick(move |_| {
        let index = step.get();
        let dimensions = cases[index / 4];
        let clipped: Vec<_> = labels.iter().filter_map(|label| {
            if !label.is_shown() { return None; }
            let size = label.get_size();
            let best = label.get_best_size();
            let pos = label.get_position();
            let parent = label.get_parent()?.get_client_size();
            (size.height < best.height || pos.y < 0 || pos.y + size.height > parent.height
                || size.width < best.width || pos.x < 0 || pos.x + size.width > parent.width)
                .then(|| json!({"label": label.get_label(), "size": [size.width,size.height],
                    "best": [best.width,best.height], "position": [pos.x,pos.y], "parent": [parent.width,parent.height]}))
        }).collect();
        let tab_size = notebook.get_client_size();
        #[cfg(target_os = "windows")]
        capture_window(&frame, &format!("{output}.{index}.png"));
        results.borrow_mut().push(json!({"window": [dimensions.0,dimensions.1],
            "tab": index % 4, "notebook": [tab_size.width,tab_size.height], "clipped_status_labels": clipped}));
        let next = index + 1;
        if next == cases.len() * 4 {
            let results = results.borrow();
            let passed = results.iter().all(|row| row["clipped_status_labels"].as_array().unwrap().is_empty()
                && row["notebook"][1].as_i64().unwrap() >= 300);
            std::fs::write(&output, serde_json::to_vec_pretty(&json!({"passed":passed,"cases":*results})).unwrap()).unwrap();
            if let Some(timer) = timer_ref.borrow_mut().take() { timer.stop(); }
            frame.destroy();
            app.exit_main_loop();
        } else {
            step.set(next);
            notebook.set_selection(next % 4);
            let (width,height) = cases[next / 4];
            frame.set_size(frame.from_dip(Size::new(width,height)));
            frame.centre();
            handles.root.layout();
            handles.root.fit_inside();
        }
    });
    timer.start(600, false);
    *timer_store.borrow_mut() = Some(timer);
}

#[cfg(target_os = "windows")]
fn capture_window(frame: &Frame, path: &str) {
    use wxdragon::dc::{BlitConfig, DeviceContext, MemoryDC, ScreenDC};
    let size = frame.get_size();
    let position = frame.get_position();
    let mut bitmap = Bitmap::new(size.width, size.height).expect("capture bitmap");
    {
        let mut memory = MemoryDC::new();
        memory.select_object(&mut bitmap);
        assert!(memory.blit(
            &ScreenDC::new(),
            BlitConfig::new(0, 0, size.width, size.height, position.x, position.y)
        ));
    }
    let rgba = bitmap.get_rgba_data().expect("capture pixels");
    image::save_buffer(
        path,
        &rgba,
        size.width as u32,
        size.height as u32,
        image::ColorType::Rgba8,
    )
    .expect("save capture");
}
