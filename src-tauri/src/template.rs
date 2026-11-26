use serde_json::Value;
use tauri::AppHandle;
use tauri_plugin_dialog::DialogExt;

/**
 * Guarda la plantilla (schema, header, footer, data, cssCode, page) como JSON
 * en un archivo que el usuario elige con el diálogo nativo. Devuelve la ruta
 * guardada o `None` si cancela.
 */
#[tauri::command]
pub async fn save_template(app: AppHandle, payload: Value) -> Result<Option<String>, String> {
    let json = serde_json::to_string_pretty(&payload).map_err(|e| e.to_string())?;

    let (tx, rx) = tokio::sync::oneshot::channel();
    app.dialog()
        .file()
        .set_file_name("plantilla.tcpl")
        .add_filter("JSON", &["json", "tcpl"])
        .save_file(move |path| {
            let _ = tx.send(path);
        });

    let Some(path) = rx.await.map_err(|e| e.to_string())? else {
        return Ok(None);
    };
    let destination = path.into_path().map_err(|e| e.to_string())?;
    std::fs::write(&destination, json).map_err(|e| format!("No se pudo guardar la plantilla: {e}"))?;

    Ok(Some(destination.display().to_string()))
}

/**
 * Abre un archivo de plantilla JSON y devuelve su contenido como string.
 * El frontend lo parsea y lo aplica al store. Devuelve `None` si cancela.
 */
#[tauri::command]
pub async fn load_template(app: AppHandle) -> Result<Option<String>, String> {
    let (tx, rx) = tokio::sync::oneshot::channel();
    app.dialog()
        .file()
        .add_filter("JSON", &["json", "tcpl"])
        .pick_file(move |path| {
            let _ = tx.send(path);
        });

    let Some(path) = rx.await.map_err(|e| e.to_string())? else {
        return Ok(None);
    };
    let destination = path.into_path().map_err(|e| e.to_string())?;
    let content = std::fs::read_to_string(&destination)
        .map_err(|e| format!("No se pudo leer la plantilla: {e}"))?;

    Ok(Some(content))
}
