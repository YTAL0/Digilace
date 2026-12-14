use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Serialize)]
pub struct DocumentoPdf {
    pub nome: String,
    pub caminho: String,
    pub tamanho_bytes: u64,
}

#[derive(Serialize)]
pub struct ResultadoPrefixo {
    pub renomeados: usize,
    pub ignorados: usize,
    pub erros: Vec<String>,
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

#[tauri::command]
fn prefixar_pdfs(caminhos: Vec<String>, prefixo: String) -> Result<ResultadoPrefixo, String> {
    if prefixo.trim().is_empty() {
        return Err("Informe um prefixo válido (ex.: 232__).".into());
    }

    if prefixo.contains('/') || prefixo.contains('\\') {
        return Err("O prefixo não pode conter barras (/ ou \\).".into());
    }

    let mut renomeados: usize = 0;
    let mut ignorados: usize = 0;
    let mut erros: Vec<String> = Vec::new();

    for caminho_str in caminhos {
        let origem = PathBuf::from(&caminho_str);

        if !origem.exists() || !origem.is_file() {
            erros.push(format!("Arquivo não encontrado: {}", caminho_str));
            continue;
        }

        let Some(pasta_pai) = origem.parent() else {
            erros.push(format!("Pasta pai inválida para: {}", caminho_str));
            continue;
        };

        let Some(nome_os) = origem.file_name() else {
            erros.push(format!("Nome de arquivo inválido para: {}", caminho_str));
            continue;
        };

        let nome_str = nome_os.to_string_lossy();

        if nome_str.starts_with(&prefixo) {
            ignorados += 1;
            continue;
        }

        let novo_nome = format!("{}{}", prefixo, nome_str);
        let destino = pasta_pai.join(novo_nome);

        if destino.exists() {
            ignorados += 1;
            continue;
        }

        match fs::rename(&origem, &destino) {
            Ok(_) => renomeados += 1,
            Err(e) => erros.push(format!("Falha ao renomear '{}': {}", nome_str, e)),
        }
    }

    Ok(ResultadoPrefixo {
        renomeados,
        ignorados,
        erros,
    })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            listar_pdfs_da_pasta,
            prefixar_pdfs
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}