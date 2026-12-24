use tauri::{AppHandle, Runtime, Manager};
use crate::utils::db_manager::{delete_repository_by_id, get_repositories, get_repository_info_by_id};
use crate::utils::models::LauncherRepository;
use crate::utils::repo_manager::{clone_new_repository, AddRepositoryError, AddedRepository};

#[tauri::command]
pub fn list_repositories<R: Runtime>(app: AppHandle<R>) -> Option<Vec<LauncherRepository>> {
    get_repositories(&app)
}

#[tauri::command]
pub fn get_repository<R: Runtime>(app: AppHandle<R>, repository_id: String) -> Option<LauncherRepository> {
    get_repository_info_by_id(&app, repository_id)
}

#[tauri::command]
pub async fn add_repository<R: Runtime>(app: AppHandle<R>, url: String) -> Result<AddedRepository, AddRepositoryError> {
    // Cloning takes a while, keep it off the main thread so the window stays responsive
    let task = tauri::async_runtime::spawn_blocking(move || {
        let path = app.path().app_data_dir().unwrap();
        let rtn = clone_new_repository(&app, &path, &url);
        match &rtn {
            Ok(r) => log::info!("Successfully added repository {} with {} game(s)", r.github_id, r.games.len()),
            Err(e) => log::warn!("Failed to add repository: {} {}", e.code, e.detail),
        }
        rtn
    });
    task.await.unwrap_or_else(|e| Err(AddRepositoryError { code: "clone_failed", detail: e.to_string() }))
}

#[tauri::command]
pub fn remove_repository<R: Runtime>(app: AppHandle<R>, id: String) -> Option<bool> {
    if id.is_empty() {
        None
    } else {
        log::info!("Removing repository {}", id);
        // TODO: Properly delete repository bullshit and disallow if installation with ANY manifest of a repo exists
        let rtn = delete_repository_by_id(&app, id.clone());
        if rtn.is_ok() {
            log::info!("Successfully removed repository {}", id);
            Some(rtn.unwrap())
        } else {
            log::warn!("Failed to remove repository {}", id);
            None
        }
    }
}