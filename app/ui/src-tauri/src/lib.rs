mod about;
mod ai;
mod aircraft;
mod aircraft_video;
pub mod api;
mod ask;
mod background;
mod burst_video;
mod cloud;
mod commands;
mod convert;
mod diagnostics;
mod edit;
mod face_video;
mod faces;
mod fins;
mod flickr;
mod flight_blanks;
mod flight_match;
mod folder_watch;
mod folders;
mod geotag;
mod import;
mod library_backup;
mod maintenance;
mod names;
mod prefs;
mod prints;
mod registers;
mod render;
mod report;
mod restart;
mod reveal;
mod route;
mod shutdown;
mod state;
mod suggest;
mod undated;
mod viewer;

use tauri::Manager;

/// `keepsake-app --self-check [out.json]`: find and run every bundled tool,
/// write what was found (JSON, to the file or stdout) and exit 0 if all
/// work. Used by the release smoke test on the installed app.
fn self_check(out: Option<&String>) -> i32 {
    let tools = keepsake_core::diag::tools(&keepsake_core::render::RenderTools::discover());
    let ok = tools.iter().all(|t| t.ok());
    let report = serde_json::json!({
        "version": keepsake_core::version(),
        "ok": ok,
        "tools": tools,
    });
    let text = serde_json::to_string_pretty(&report).unwrap_or_default();
    match out {
        Some(p) => {
            if std::fs::write(p, text).is_err() {
                return 2;
            }
        }
        None => println!("{text}"),
    }
    i32::from(!ok)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    diagnostics::mark_start();
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("--self-check") {
        std::process::exit(self_check(args.get(2)));
    }
    restart::wait_for_old();
    diagnostics::init();
    // ExifTool and FFmpeg end with the app, so none is left running to block
    // the next installer (Windows: a job object).
    if let Err(e) = keepsake_platform::close_helpers_with_app() {
        tracing::warn!("helpers may outlive the app: {e}");
    }
    let result = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(state::AppState::default())
        .setup(|app| {
            // The installed app's tools are in its resource folder, laid out
            // like vendor/ (tauri.windows.conf.json).
            if let Ok(dir) = app.path().resource_dir() {
                if keepsake_core::probe::ToolPaths::in_vendor(&dir)
                    .ffprobe
                    .is_file()
                {
                    keepsake_core::probe::tools::set_bundled(dir);
                }
            }
            // The main window is made here (not from the config) so the UI
            // tests can give WebView2 a debugging port.
            let conf = app
                .config()
                .app
                .windows
                .first()
                .cloned()
                .ok_or("no window in tauri.conf.json")?;
            let mut main = tauri::WebviewWindowBuilder::from_config(app.handle(), &conf)?;
            if let Some(args) = state::browser_args() {
                main = main.additional_browser_args(&args);
            }
            main.build()?;
            commands::open_default_in_background(app.handle());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_version,
            commands::app_info,
            about::third_party_notices,
            about::about_open,
            commands::library_create,
            commands::library_open,
            commands::view_open,
            commands::view_rows,
            commands::view_index_of,
            commands::view_recount,
            commands::calendar,
            commands::folder_tree,
            commands::facets,
            commands::sidebar,
            commands::details,
            edit::edit_rating,
            edit::edit_label,
            edit::edit_comment,
            edit::edit_keywords,
            edit::edit_replace_keywords,
            edit::edit_reject_ai_tags,
            edit::selection_summary,
            edit::keywords,
            render::render_status,
            render::render_set_visible,
            render::render_start,
            render::render_stop,
            import::import_scan,
            import::card_thumb,
            import::presets_list,
            import::preset_save,
            import::import_check,
            import::import_start,
            import::import_cancel,
            viewer::full_image,
            viewer::asset_members,
            viewer::video_info,
            viewer::open_external,
            viewer::metadata_all,
            viewer::open_choices,
            reveal::original_place,
            reveal::show_in_folder,
            edit::time_shift_preview,
            edit::time_shift_apply,
            edit::time_zone_apply,
            maintenance::backup_overview,
            maintenance::backup_run,
            maintenance::verify_run,
            maintenance::maint_cancel,
            report::library_report,
            report::library_report_csv,
            ask::ask,
            report::aircraft_report,
            report::aircraft_report_csv,
            report::flight_report,
            report::flight_report_csv,
            report::place_report,
            report::place_report_csv,
            folders::folder_add,
            folders::edited_folders,
            folders::edited_folder_add,
            folders::edited_folder_remove,
            folders::folder_rescan,
            library_backup::library_backup_info,
            library_backup::library_backup_set,
            library_backup::library_backup_now,
            library_backup::library_backup_stop,
            library_backup::library_backup_restore,
            prefs::settings_get,
            prefs::settings_set,
            prefs::cache_remove_old,
            prefs::preset_delete,
            diagnostics::diagnostic_report,
            diagnostics::open_log_folder,
            diagnostics::log_ui_error,
            diagnostics::crash_notice,
            diagnostics::crash_dismiss,
            diagnostics::ui_ready,
            diagnostics::startup_ms,
            ai::ai_status,
            ai::ai_enable,
            ai::ai_install_cancel,
            ai::ai_remove_model,
            ai::ai_duplicates,
            ai::ai_analyze_range,
            ai::ai_range_status,
            ai::ai_analyze_folder,
            ai::ai_folder_status,
            ai::ai_folder_stop,
            ai::ai_analyze_undated,
            ai::ai_undated_status,
            ai::ai_undated_stop,
            ai::ai_range_stop,
            ai::ai_duplicate_day,
            ai::ai_keep_of_group,
            ai::ai_set_choice,
            ai::ai_tags,
            ai::ai_tag_decide,
            cloud::ai_cloud_info,
            cloud::ai_cloud_set_key,
            cloud::ai_cloud_set_model,
            cloud::ai_cloud_set_default,
            cloud::ai_cloud_tag,
            cloud::ai_cloud_status,
            cloud::ai_cloud_stop,
            aircraft::aircraft_status,
            aircraft::aircraft_enable,
            aircraft::aircraft_install_cancel,
            aircraft::aircraft_remove_models,
            aircraft::aircraft_read,
            aircraft::aircraft_read_status,
            aircraft::aircraft_read_stop,
            aircraft::aircraft_cloud_read,
            aircraft::aircraft_target_ids,
            aircraft::aircraft_waiting_ids,
            aircraft::aircraft_review,
            aircraft::aircraft_set_confidence,
            aircraft::aircraft_accept,
            aircraft::aircraft_dismiss,
            aircraft::aircraft_set_lookup,
            aircraft::aircraft_same_plane,
            aircraft::aircraft_add_keywords,
            aircraft::aircraft_built,
            aircraft::aircraft_set_built,
            aircraft::aircraft_built_install,
            aircraft::aircraft_built_cancel,
            aircraft::aircraft_built_remove,
            route::aircraft_route_status,
            route::aircraft_set_route,
            route::aircraft_set_route_eastern,
            route::aircraft_route_again,
            route::aircraft_route_set_code,
            route::aircraft_set_route_source,
            route::flightradar_set_token,
            route::flightradar_test,
            route::fr24_aircraft,
            route::fr24_aircraft_status,
            route::fr24_set_auto,
            registers::aircraft_registers,
            registers::aircraft_register_update,
            registers::aircraft_register_cancel,
            registers::aircraft_register_remove,
            fins::aircraft_fins,
            fins::aircraft_fins_import,
            fins::aircraft_fins_csv,
            fins::aircraft_fins_learn,
            fins::aircraft_fin_forget,
            flight_match::flight_export_default_name,
            flight_match::flight_export_start,
            flight_match::flight_export_status,
            flight_match::flight_export_cancel,
            flight_match::flight_import_preview,
            flight_match::flight_import_apply,
            flight_blanks::flight_blanks_scan,
            flight_blanks::flight_blanks_export,
            flight_blanks::flight_blanks_preview,
            flight_blanks::flight_blanks_fill,
            flight_blanks::flight_blanks_status,
            flight_blanks::flight_blanks_stop,
            flight_match::flight_matches,
            flight_match::flight_match_counts,
            flight_match::flight_match_accept,
            flight_match::flight_match_replacement,
            flight_match::flight_match_replacement_many,
            flight_match::flight_match_accept_many,
            flight_match::flight_match_accept_with,
            flight_match::flight_match_proposal,
            flight_match::flight_thumbs,
            flight_match::flight_airport_keywords,
            flight_match::flight_match_reject_many,
            flight_match::flight_match_reopen_many,
            flight_match::flight_match_reject,
            flight_match::flight_match_reopen,
            flight_match::flight_match_add_route_keywords,
            flight_match::flight_match_add_registration,
            registers::aircraft_register,
            route::fr24_aircraft_start,
            route::fr24_aircraft_stop,
            route::opensky_set_credentials,
            route::opensky_test,
            route::aircraft_route,
            route::aircraft_route_fill,
            route::aircraft_route_fill_status,
            route::aircraft_route_fill_choose,
            route::aircraft_route_stop,
            route::aircraft_route_review,
            route::aircraft_read_flight,
            route::aircraft_route_accept,
            route::aircraft_route_suggest,
            flickr::flickr_status,
            flickr::flickr_set_app,
            flickr::flickr_sign_in_start,
            flickr::flickr_sign_in_finish,
            flickr::flickr_sign_out,
            flickr::flickr_test,
            flickr::flickr_open,
            flickr::flickr_prepare,
            flickr::flickr_upload,
            flickr::flickr_upload_status,
            flickr::flickr_upload_stop,
            flickr::flickr_account_read,
            flickr::flickr_account,
            flickr::flickr_account_day,
            flickr::flickr_map,
            flickr::flickr_map_add,
            flickr::flickr_map_stop,
            flickr::flickr_map_setting,
            flickr::flickr_groups,
            flickr::flickr_groups_read,
            flickr::flickr_groups_stop,
            flickr::flickr_groups_csv,
            flickr::flickr_groups_for,
            suggest::edit_suggestions,
            suggest::edit_suggestions_ask,
            suggest::edit_suggestions_stop,
            suggest::edit_suggestions_camera_raw,
            suggest::edit_suggestions_camera_raw_many,
            suggest::edit_suggestions_photos,
            faces::faces_status,
            faces::faces_enable,
            faces::faces_install_cancel,
            faces::faces_scan_all,
            faces::faces_stop,
            faces::faces_delete_all,
            faces::faces_remove_models,
            faces::faces_of_photo,
            faces::faces_people,
            faces::faces_tree,
            faces::subjects_tree,
            faces::faces_name,
            faces::faces_tag_person,
            faces::faces_find,
            faces::faces_suggest,
            faces::faces_review,
            faces::faces_decide,
            faces::faces_check,
            faces::faces_not_person,
            faces::faces_not_face,
            faces::faces_set_primary,
            faces::faces_report,
            faces::faces_unnamed_groups,
            faces::faces_name_many,
            faces::faces_split,
            faces::faces_known,
            faces::faces_known_count,
            faces::faces_known_answer,
            faces::faces_not_faces,
            faces::faces_dont_know,
            faces::faces_put_back,
            geotag::geotag_list,
            geotag::geotag_service,
            geotag::geotag_decide,
            geotag::geotag_describe,
            geotag::geotag_confirm,
            geotag::geotag_rename,
            geotag::geotag_spots,
            geotag::place_spots,
            geotag::place_spot_add,
            geotag::geotag_ask,
            geotag::geotag_save,
            geotag::geotag_status,
            geotag::geotag_stop,
            geotag::geotag_open,
            names::names_list,
            names::names_together,
            names::names_status,
            names::names_rename,
            names::names_finish,
            prints::prints_report,
            prints::prints_of_photo,
            prints::prints_answer,
            undated::undated_report,
            undated::undated_look,
            undated::undated_look_status,
            undated::undated_look_stop,
            undated::undated_move,
            undated::undated_date,
            aircraft_video::aircraft_video_choose,
            aircraft_video::aircraft_video_show,
            aircraft_video::aircraft_video_photos,
            aircraft_video::aircraft_video_save,
            aircraft_video::aircraft_video_default_name,
            aircraft_video::aircraft_video_make,
            aircraft_video::aircraft_video_status,
            aircraft_video::aircraft_video_cancel,
            burst_video::burst_list,
            burst_video::burst_photos,
            burst_video::burst_sound_sample,
            burst_video::burst_video_make,
            burst_video::burst_video_status,
            burst_video::burst_video_cancel,
            face_video::face_video_choose,
            face_video::face_video_status,
            face_video::face_video_cancel,
            face_video::face_video_days,
            face_video::face_video_save,
            face_video::face_video_default_name,
            face_video::face_video_make,
        ])
        .build(tauri::generate_context!());
    let app = match result {
        Ok(app) => app,
        Err(e) => {
            eprintln!("Keepsake could not start: {e}");
            std::process::exit(1);
        }
    };
    app.run(|handle, event| {
        // Closing the window ends the process without dropping anything:
        // stop the helpers first, or ExifTool keeps running.
        if let tauri::RunEvent::Exit = event {
            shutdown::on_exit(&handle.state::<state::AppState>());
            restart::at_exit();
        }
    });
}

#[cfg(test)]
mod tests {
    #[test]
    fn self_check_writes_its_report_where_asked() {
        let d = tempfile::tempdir().unwrap();
        let out = d.path().join("self-check.json");
        let code = super::self_check(Some(&out.to_string_lossy().into_owned()));
        let v: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&out).unwrap()).unwrap();
        assert_eq!(v["version"], keepsake_core::version());
        assert_eq!(v["tools"].as_array().unwrap().len(), 4);
        assert_eq!(code == 0, v["ok"].as_bool().unwrap());
    }
}
