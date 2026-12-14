<script setup lang="ts">
import { computed, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";

type CategoriaArquivo = "comics" | "books" | "docs" | "others";

interface DocumentoArquivo {
  nome: string;
  caminho: string;
  tamanho_bytes: number;
  categoria: CategoriaArquivo;
}

interface ResultadoPrefixo {
  renomeados: number;
  ignorados: number;
  erros: string[];
}

const caminhoPasta = ref("");
const documentos = ref<DocumentoArquivo[]>([]);
const selecionados = ref<string[]>([]);
const prefixo = ref("DOC_");
const filtroAtivo = ref<CategoriaArquivo | "all">("all");
const erro = ref("");
const feedback = ref("");
const carregando = ref(false);
const renomeando = ref(false);

const contagens = computed(() => {
  const counts = { comics: 0, books: 0, docs: 0, others: 0 };
  for (const doc of documentos.value) {
    counts[doc.categoria] += 1;
  }
  return counts;
});

const documentosFiltrados = computed(() => {
  if (filtroAtivo.value === "all") return documentos.value;
  return documentos.value.filter((doc) => doc.categoria === filtroAtivo.value);
});

async function escolherPasta() {
  erro.value = "";
  feedback.value = "";
  try {
    const selecionada = await open({
      directory: true,
      multiple: false,
      title: "Escolha uma pasta para o Digilace",
    });

    if (typeof selecionada === "string" && selecionada.length > 0) {
      caminhoPasta.value = selecionada;
      filtroAtivo.value = "all";
      await buscarArquivos();
    }
  } catch (e) {
    erro.value = `Erro ao abrir seletor de pasta: ${String(e)}`;
  }
}

async function buscarArquivos() {
  erro.value = "";
  documentos.value = [];
  selecionados.value = [];

  if (!caminhoPasta.value.trim()) {
    erro.value = "Escolha ou informe o caminho de uma pasta antes de buscar.";
    return;
  }

  carregando.value = true;
  try {
    documentos.value = await invoke<DocumentoArquivo[]>("listar_arquivos_da_pasta", {
      caminhoPasta: caminhoPasta.value.trim(),
    });
  } catch (e) {
    erro.value = String(e);
  } finally {
    carregando.value = false;
  }
}

function alternarFiltro(cat: CategoriaArquivo) {
  filtroAtivo.value = filtroAtivo.value === cat ? "all" : cat;
}

function selecionarTodosVisiveis() {
  const caminhosVisiveis = documentosFiltrados.value.map((d) => d.caminho);
  const todosJaSelecionados =
    caminhosVisiveis.length > 0 &&
    caminhosVisiveis.every((c) => selecionados.value.includes(c));

  if (todosJaSelecionados) {
    selecionados.value = selecionados.value.filter((c) => !caminhosVisiveis.includes(c));
  } else {
    selecionados.value = Array.from(new Set([...selecionados.value, ...caminhosVisiveis]));
  }
}

async function aplicarPrefixo() {
  erro.value = "";
  feedback.value = "";

  if (selecionados.value.length === 0) {
    erro.value = "Selecione pelo menos um arquivo antes de renomear.";
    return;
  }

  if (!prefixo.value.trim()) {
    erro.value = "Informe um prefixo (ex.: CMC_, BKS_, DOC_).";
    return;
  }

  renomeando.value = true;
  try {
    const res = await invoke<ResultadoPrefixo>("prefixar_pdfs", {
      caminhos: selecionados.value,
      prefixo: prefixo.value.trim(),
    });

    feedback.value = `Renomeados: ${res.renomeados} | Ignorados: ${res.ignorados}`;
    if (res.erros.length > 0) {
      erro.value = res.erros.join(" | ");
    }

    await buscarArquivos();
  } catch (e) {
    erro.value = String(e);
  } finally {
    renomeando.value = false;
  }
}
</script>

<template>
  <main class="palacio">
    <form class="barra-busca" @submit.prevent="buscarArquivos">
      <input
        v-model="caminhoPasta"
        type="text"
        placeholder="Caminho da pasta..."
      />
      <button type="button" @click="escolherPasta" :disabled="carregando">
        Escolher pasta
      </button>
      <button type="submit" :disabled="carregando">
        {{ carregando ? "A carregar..." : "Carregar" }}
      </button>
    </form>

    <p v-if="erro" class="erro">{{ erro }}</p>
    <p v-if="feedback" class="feedback">{{ feedback }}</p>

    <section class="blocos">
      <button type="button" class="bloco-wrapper" @click="alternarFiltro('comics')">
        <div class="bloco" :class="{ ativo: filtroAtivo === 'comics' }">Comics</div>
        <span class="contador">{{ contagens.comics }}</span>
      </button>

      <button type="button" class="bloco-wrapper" @click="alternarFiltro('books')">
        <div class="bloco" :class="{ ativo: filtroAtivo === 'books' }">Books</div>
        <span class="contador">{{ contagens.books }}</span>
      </button>

      <button type="button" class="bloco-wrapper" @click="alternarFiltro('docs')">
        <div class="bloco" :class="{ ativo: filtroAtivo === 'docs' }">Docs</div>
        <span class="contador">{{ contagens.docs }}</span>
      </button>

      <button type="button" class="bloco-wrapper" @click="alternarFiltro('others')">
        <div class="bloco" :class="{ ativo: filtroAtivo === 'others' }">Others</div>
        <span class="contador">{{ contagens.others }}</span>
      </button>
    </section>

    <section v-if="documentos.length > 0" class="barra-acoes">
      <div class="atalhos-prefixo">
        <button type="button" @click="prefixo = 'CMC_'">CMC_</button>
        <button type="button" @click="prefixo = 'BKS_'">BKS_</button>
        <button type="button" @click="prefixo = 'DOC_'">DOC_</button>
      </div>

      <input
        v-model="prefixo"
        type="text"
        class="input-prefixo"
        placeholder="Prefixo (ex.: DOC_)"
      />

      <button type="button" @click="selecionarTodosVisiveis">
        Selecionar visíveis
      </button>

      <button type="button" @click="aplicarPrefixo" :disabled="renomeando">
        {{ renomeando ? "A renomear..." : `Aplicar (${selecionados.length})` }}
      </button>
    </section>

    <ul v-if="documentosFiltrados.length > 0" class="lista">
      <li v-for="doc in documentosFiltrados" :key="doc.caminho" class="item">
        <label class="item-label">
          <input
            v-model="selecionados"
            type="checkbox"
            :value="doc.caminho"
          />
          <strong>{{ doc.nome }}</strong>
        </label>
        <small>{{ doc.categoria.toUpperCase() }}</small>
      </li>
    </ul>
  </main>
</template>

<style scoped>
.palacio {
  min-height: 100vh;
  background: #050505;
  color: #ffffff;
  padding: 2rem;
  font-family: system-ui, -apple-system, sans-serif;
}

.barra-busca {
  display: flex;
  gap: 0.5rem;
  max-width: 720px;
  margin: 0 auto 2rem;
}

.barra-busca input,
.input-prefixo {
  padding: 0.55rem 0.75rem;
  border-radius: 8px;
  border: 1px solid #333;
  background: #141414;
  color: #fff;
}

.barra-busca input {
  flex: 1;
}

.input-prefixo {
  width: 130px;
}

.barra-busca button,
.barra-acoes button {
  padding: 0.55rem 0.9rem;
  border-radius: 8px;
  border: 1px solid #333;
  background: #1f1f1f;
  color: #fff;
  cursor: pointer;
}

.blocos {
  display: flex;
  justify-content: center;
  gap: 3.5rem;
  flex-wrap: wrap;
  margin-bottom: 2rem;
}

.bloco-wrapper {
  background: transparent;
  border: none;
  color: inherit;
  cursor: pointer;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 0.65rem;
}

.bloco {
  width: 118px;
  height: 82px;
  border-radius: 18px;
  background: #7c7979;
  color: #ffffff;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 1.05rem;
  font-weight: 500;
  transition: transform 0.15s ease, outline 0.15s ease;
}

.bloco-wrapper:hover .bloco {
  transform: translateY(-2px);
}

.bloco.ativo {
  outline: 2px solid #ffffff;
}

.contador {
  font-size: 0.95rem;
  color: #ffffff;
}

.barra-acoes {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem;
  align-items: center;
  max-width: 720px;
  margin: 0 auto 1.25rem;
}

.atalhos-prefixo {
  display: flex;
  gap: 0.35rem;
}

.lista {
  max-width: 720px;
  margin: 0 auto;
  list-style: none;
  padding: 0;
}

.item {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 0.6rem 0.75rem;
  border-bottom: 1px solid #1e1e1e;
}

.item-label {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  cursor: pointer;
}

.erro {
  color: #ff6b6b;
  text-align: center;
}

.feedback {
  color: #7ee787;
  text-align: center;
}
</style>