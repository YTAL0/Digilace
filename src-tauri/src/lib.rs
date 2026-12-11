use serde::Serialize;
use std::fs;
use std::path::Path;

#[derive(Serialize)]
pub struct DocumentoPdf {
    pub nome: String,
    pub caminho: String,
    pub tamanho_bytes: u64,
}
#[tauri::command]
fn listar_pdfs_da_pasta(caminho_pasta: String) -> Result<Vec<DocumentoPdf>, String> {
    let path = Path::new(&caminho_pasta);

    if !path.exists() || !path.is_dir() {
        return Err("O caminho informado não é uma pasta válida.".into());
    }

    let mut documentos = Vec::new();
    let entradas = fs::read_dir(path).map_err(|e| format!("Erro ao ler pasta: {}", e))?;

    for entrada in entradas.flatten() {
        let caminho_arquivo = entrada.path();

        if caminho_arquivo.is_file() {
            let eh_pdf = caminho_arquivo
                .extension()
                .and_then(|ext| ext.to_str())
                .map(|ext| ext.eq_ignore_ascii_case("pdf"))
                .unwrap_or(false);

            if eh_pdf {
                let nome = caminho_arquivo
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("Sem nome")
                    .to_string();

                let tamanho_bytes = entrada.metadata().map(|m| m.len()).unwrap_or(0);

                documentos.push(DocumentoPdf {
                    nome,
                    caminho: caminho_arquivo.to_string_lossy().to_string(),
                    tamanho_bytes,
                });
            }
        }
    }

    Ok(documentos)
}
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![listar_pdfs_da_pasta])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}