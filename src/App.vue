<script setup lang="ts">
import { computed, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";

interface DocumentoPdf {
  nome: string;
  caminho: string;
  tamanho_bytes: number;
}

interface ResultadoPrefixo {
  renomeados: number;
  ignorados: number;
  erros: string[];
}

const caminhoPasta = ref("");
const documentos = ref<DocumentoPdf[]>([]);
const selecionados = ref<string[]>([]);
const prefixo = ref("232__");
const resumoPrefixo = ref("");
const erro = ref("");
const carregando = ref(false);

const todosSelecionados = computed(() => {
  return (
    documentos.value.length > 0 &&
    selecionados.value.length === documentos.value.length
  );
});

function alternarTodos() {
  if (todosSelecionados.value) {
    selecionados.value = [];
  } else {
    selecionados.value = documentos.value.map((d) => d.caminho);
  }
}

async function escolherPasta() {
  erro.value = "";
  resumoPrefixo.value = "";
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
  selecionados.value = [];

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

async function aplicarPrefixo() {
  erro.value = "";
  resumoPrefixo.value = "";

  if (selecionados.value.length === 0) {
    erro.value = "Selecione pelo menos um PDF para aplicar o prefixo.";
    return;
  }

  carregando.value = true;
  try {
    const res = await invoke<ResultadoPrefixo>("prefixar_pdfs", {
      caminhos: selecionados.value,
      prefixo: prefixo.value,
    });

    resumoPrefixo.value = `Renomeados: ${res.renomeados} | Ignorados: ${res.ignorados}`;
    if (res.erros.length > 0) {
      erro.value = res.erros.join(" | ");
    }

    await buscarPdfs();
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
        {{ carregando ? "Processando..." : "Listar PDFs" }}
      </button>
    </form>

    <div v-if="documentos.length > 0" class="acoes-lote">
      <label class="check-all">
        <input
          type="checkbox"
          :checked="todosSelecionados"
          @change="alternarTodos"
        />
        <span>Selecionar todos ({{ selecionados.length }}/{{ documentos.length }})</span>
      </label>

      <div class="prefixo-box">
        <input
          v-model="prefixo"
          type="text"
          placeholder="Prefixo (ex.: 232__)"
          class="input-prefixo"
        />
        <button
          type="button"
          @click="aplicarPrefixo"
          :disabled="carregando || selecionados.length === 0"
        >
          Aplicar prefixo
        </button>
      </div>
    </div>

    <p v-if="resumoPrefixo" class="sucesso">{{ resumoPrefixo }}</p>
    <p v-if="erro" class="erro">{{ erro }}</p>

    <div v-if="documentos.length > 0" class="lista">
      <ul>
        <li v-for="doc in documentos" :key="doc.caminho" class="item-pdf">
          <label class="linha-doc">
            <input
              type="checkbox"
              :value="doc.caminho"
              v-model="selecionados"
            />
            <div class="info-doc">
              <strong>{{ doc.nome }}</strong>
              <span>{{ formatarTamanho(doc.tamanho_bytes) }}</span>
              <small>{{ doc.caminho }}</small>
            </div>
          </label>
        </li>
      </ul>
    </div>
  </main>
</template>

<style scoped>
.container {
  max-width: 760px;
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
.barra-busca button,
.prefixo-box button {
  padding: 0.6rem 1rem;
  border-radius: 6px;
  cursor: pointer;
}
.acoes-lote {
  display: flex;
  flex-wrap: wrap;
  justify-content: space-between;
  align-items: center;
  gap: 0.75rem;
  margin-top: 1.25rem;
  padding: 0.75rem;
  border-radius: 8px;
  border: 1px solid #3333;
}
.check-all {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  cursor: pointer;
}
.prefixo-box {
  display: flex;
  gap: 0.5rem;
  align-items: center;
}
.input-prefixo {
  width: 140px;
  padding: 0.5rem 0.65rem;
  border-radius: 6px;
  border: 1px solid #555;
}
.sucesso {
  color: #2e8b57;
  margin-top: 0.75rem;
  font-weight: 500;
}
.erro {
  color: #e05252;
  margin-top: 0.75rem;
}
.lista {
  margin-top: 1rem;
}
.lista ul {
  list-style: none;
  padding: 0;
  margin: 0;
}
.item-pdf {
  padding: 0.75rem;
  border-bottom: 1px solid #3333;
}
.linha-doc {
  display: flex;
  align-items: flex-start;
  gap: 0.75rem;
  cursor: pointer;
}
.info-doc {
  display: flex;
  flex-direction: column;
  gap: 0.15rem;
}
.info-doc small {
  opacity: 0.65;
  word-break: break-all;
}
</style>