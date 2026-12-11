<script setup lang="ts">
import { ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";

interface DocumentoPdf {
  nome: string;
  caminho: string;
  tamanho_bytes: number;
}

const caminhoPasta = ref("");
const documentos = ref<DocumentoPdf[]>([]);
const erro = ref("");
const carregando = ref(false);

async function escolherPasta() {
  erro.value = "";
  try {
    const selecionada = await open({
      directory: true,
      multiple: false,
      title: "Escolha uma pasta para o Digilace",
    });
    if (typeof selecionada === "string" && selecionada.length > 0) {
      caminhoPasta.value = selecionada;
      await buscarPdfs();
    }
  } catch (e) {
    erro.value = `Erro ao abrir seletor de pasta: ${String(e)}`;
  }
}

async function buscarPdfs() {
  erro.value = "";
  documentos.value = [];

  if (!caminhoPasta.value.trim()) {
    erro.value = "Escolha ou informe o caminho de uma pasta antes de buscar.";
    return;
  }

  carregando.value = true;
  try {
    const resultado = await invoke<DocumentoPdf[]>("listar_pdfs_da_pasta", {
      caminhoPasta: caminhoPasta.value.trim(),
    });
    documentos.value = resultado;
  } catch (e) {
    erro.value = String(e);
  } finally {
    carregando.value = false;
  }
}

function formatarTamanho(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  const kb = bytes / 1024;
  if (kb < 1024) return `${kb.toFixed(1)} KB`;
  return `${(kb / 1024).toFixed(2)} MB`;
}
</script>

<template>
  <main class="container">
    <h1>Digilace</h1>
    <p class="subtitulo">Palácio Digital — Estante Local de PDFs</p>

    <form class="barra-busca" @submit.prevent="buscarPdfs">
      <input
        v-model="caminhoPasta"
        type="text"
        placeholder="Ex.: C:\Users\ytalo\Downloads"
      />
      <button type="button" @click="escolherPasta" :disabled="carregando">
        Escolher pasta
      </button>
      <button type="submit" :disabled="carregando">
        {{ carregando ? "Buscando..." : "Listar PDFs" }}
      </button>
    </form>

    <p v-if="erro" class="erro">{{ erro }}</p>

    <div v-if="documentos.length > 0" class="lista">
      <p class="contador">{{ documentos.length }} PDF(s) encontrado(s)</p>
      <ul>
        <li v-for="doc in documentos" :key="doc.caminho" class="item-pdf">
          <strong>{{ doc.nome }}</strong>
          <span>{{ formatarTamanho(doc.tamanho_bytes) }}</span>
          <small>{{ doc.caminho }}</small>
        </li>
      </ul>
    </div>
  </main>
</template>

<style scoped>
.container {
  max-width: 720px;
  margin: 2rem auto;
  padding: 0 1rem;
  font-family: system-ui, -apple-system, sans-serif;
}
.subtitulo {
  opacity: 0.75;
  margin-top: -0.5rem;
  margin-bottom: 1.5rem;
}
.barra-busca {
  display: flex;
  gap: 0.5rem;
}
.barra-busca input {
  flex: 1;
  padding: 0.6rem 0.8rem;
  border-radius: 6px;
  border: 1px solid #555;
}
.barra-busca button {
  padding: 0.6rem 1rem;
  border-radius: 6px;
  cursor: pointer;
}
.erro {
  color: #e05252;
  margin-top: 0.75rem;
}
.lista {
  margin-top: 1.5rem;
}
.item-pdf {
  display: flex;
  flex-direction: column;
  gap: 0.15rem;
  padding: 0.75rem;
  border-bottom: 1px solid #3333;
}
.item-pdf small {
  opacity: 0.65;
  word-break: break-all;
}
</style>