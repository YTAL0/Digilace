use serde::Serialize;
use std::fs;
use std::path::Path;

const PREFIXOS_CATEGORIA: [&str; 3] = ["CMC_", "BKS_", "DOC_"];

#[derive(Serialize, Clone, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum CategoriaArquivo {
    Comics,
    Books,
    Docs,
    Others,
}

#[derive(Serialize)]
pub struct DocumentoArquivo {
    pub nome: String,
    pub caminho: String,
    pub tamanho_bytes: u64,
    pub categoria: CategoriaArquivo,
}

#[derive(Serialize)]
pub struct ResultadoPrefixo {
    pub renomeados: usize,
    pub ignorados: usize,
    pub erros: Vec<String>,
}

fn classificar_arquivo(nome: &str, extensao_lower: &str) -> CategoriaArquivo {
    let nome_upper = nome.to_uppercase();

    if nome_upper.starts_with("CMC_") || extensao_lower == "cbz" || extensao_lower == "cbr" {
        CategoriaArquivo::Comics
    } else if nome_upper.starts_with("BKS_") {
        CategoriaArquivo::Books
    } else if nome_upper.starts_with("DOC_") {
        CategoriaArquivo::Docs
    } else {
        CategoriaArquivo::Others
    }
}

fn remover_prefixo_categoria_existente(nome: &str) -> &str {
    let nome_upper = nome.to_uppercase();
    for prefixo in PREFIXOS_CATEGORIA {
        if nome_upper.starts_with(prefixo) && nome.len() >= prefixo.len() {
            return &nome[prefixo.len()..];
        }
    }
    nome
}

#[tauri::command]
fn listar_arquivos_da_pasta(caminho_pasta: String) -> Result<Vec<DocumentoArquivo>, String> {
    let path = Path::new(&caminho_pasta);

    if !path.exists() || !path.is_dir() {
        return Err("O caminho informado não é uma pasta válida.".into());
    }

    let mut documentos = Vec::new();
    let entradas = fs::read_dir(path).map_err(|e| format!("Erro ao ler pasta: {}", e))?;

    for entrada in entradas.flatten() {
        let caminho_arquivo = entrada.path();

        if caminho_arquivo.is_file() {
            let ext_lower = caminho_arquivo
                .extension()
                .and_then(|ext| ext.to_str())
                .map(|ext| ext.to_ascii_lowercase())
                .unwrap_or_default();

            let suportado = matches!(ext_lower.as_str(), "pdf" | "cbz" | "cbr");

            if suportado {
                let nome = caminho_arquivo
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("Sem nome")
                    .to_string();

                let tamanho_bytes = entrada.metadata().map(|m| m.len()).unwrap_or(0);
                let categoria = classificar_arquivo(&nome, &ext_lower);

                documentos.push(DocumentoArquivo {
                    nome,
                    caminho: caminho_arquivo.to_string_lossy().to_string(),
                    tamanho_bytes,
                    categoria,
                });
            }
        }
    }

    Ok(documentos)
}

#[tauri::command]
fn prefixar_pdfs(caminhos: Vec<String>, prefixo: String) -> Result<ResultadoPrefixo, String> {
    let prefixo_limpo = prefixo.trim();
    if prefixo_limpo.is_empty() {
        return Err("Informe um prefixo antes de aplicar.".into());
    }

    let mut renomeados = 0;
    let mut ignorados = 0;
    let mut erros = Vec::new();

    for caminho_str in caminhos {
        let origem = Path::new(&caminho_str);

        if !origem.exists() || !origem.is_file() {
            erros.push(format!("Arquivo não encontrado: {}", caminho_str));
            continue;
        }

        let Some(pai) = origem.parent() else {
            erros.push(format!("Pasta pai inválida para: {}", caminho_str));
            continue;
        };

        let Some(nome_os) = origem.file_name() else {
            erros.push(format!("Nome de arquivo inválido: {}", caminho_str));
            continue;
        };

        let nome_str = nome_os.to_string_lossy();

        if nome_str.starts_with(prefixo_limpo) {
            ignorados += 1;
            continue;
        }

        let base_sem_prefixo = if PREFIXOS_CATEGORIA
            .iter()
            .any(|p| prefixo_limpo.eq_ignore_ascii_case(p))
        {
            remover_prefixo_categoria_existente(&nome_str)
        } else {
            &nome_str
        };

        let novo_nome = format!("{}{}", prefixo_limpo, base_sem_prefixo);
        let destino = pai.join(&novo_nome);

        if destino.exists() {
            erros.push(format!("Já existe um arquivo chamado '{}'.", novo_nome));
            continue;
        }

        match fs::rename(origem, &destino) {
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
            listar_arquivos_da_pasta,
            prefixar_pdfs
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}