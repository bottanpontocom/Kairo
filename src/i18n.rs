#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Locale {
    En,
    PtBr,
}

impl Locale {
    pub fn from_locale(value: &str) -> Self {
        let language = value.split(['-', '_', '.', '@']).next().unwrap_or("");
        if language.eq_ignore_ascii_case("pt") {
            Self::PtBr
        } else {
            Self::En
        }
    }

    pub fn system() -> Self {
        Self::from_locale(&sys_locale::get_locale().unwrap_or_default())
    }

    pub fn text(self, key: &str) -> &'static str {
        match (self, key) {
            (Self::PtBr, "today") => "Hoje",
            (Self::PtBr, "subtitle") => "SEU DIA, EM ORDEM",
            (Self::PtBr, "stream1") => "Fluxo 1",
            (Self::PtBr, "stream2") => "Fluxo 2",
            (Self::PtBr, "settings") => "Configurações",
            (Self::PtBr, "new_task") => "Adicionar uma prioridade...",
            (Self::PtBr, "add") => "+ Adicionar",
            (Self::PtBr, "empty") => "Nenhuma prioridade ainda.",
            (Self::PtBr, "ghosts") => "SUGESTÕES DE DIAS ANTERIORES",
            (Self::PtBr, "delete") => "Excluir tarefa",
            (Self::PtBr, "dismiss") => "Dispensar sugestão",
            (Self::PtBr, "drag") => "Arraste para reordenar",
            (Self::PtBr, "path1") => "Arquivo do fluxo 1",
            (Self::PtBr, "path2") => "Arquivo do fluxo 2",
            (Self::PtBr, "accent") => "Cor de destaque",
            (Self::PtBr, "save") => "Salvar",
            (Self::PtBr, "cancel") => "Cancelar",
            (Self::PtBr, "invalid_color") => "Use uma cor hexadecimal, por exemplo #38BDF8.",
            (Self::PtBr, "invalid_paths") => "Escolha dois arquivos diferentes e não vazios.",
            (Self::PtBr, "config_path_conflict") => {
                "Os arquivos dos fluxos devem ser diferentes do arquivo de configurações."
            }
            (Self::PtBr, "unknown_argument") => "Argumento desconhecido",
            (Self::PtBr, "missing_path") => "Falta o caminho para",
            (Self::PtBr, "error") => "Não foi possível acessar ou salvar os dados",
            (Self::PtBr, "retry") => "Tentar novamente",
            (Self::PtBr, "open_github") => "Abrir GitHub",
            (Self::PtBr, "help") => "Arraste ou use Alt + ↑ / ↓ para mudar a prioridade.",
            (_, "today") => "Today",
            (_, "subtitle") => "YOUR DAY, IN ORDER",
            (_, "stream1") => "Stream 1",
            (_, "stream2") => "Stream 2",
            (_, "settings") => "Settings",
            (_, "new_task") => "Add a priority...",
            (_, "add") => "+ Add",
            (_, "empty") => "No priorities yet.",
            (_, "ghosts") => "SUGGESTIONS FROM PREVIOUS DAYS",
            (_, "delete") => "Delete task",
            (_, "dismiss") => "Dismiss suggestion",
            (_, "drag") => "Drag to reorder",
            (_, "path1") => "Stream 1 file",
            (_, "path2") => "Stream 2 file",
            (_, "accent") => "Accent color",
            (_, "save") => "Save",
            (_, "cancel") => "Cancel",
            (_, "invalid_color") => "Use a hex color, for example #38BDF8.",
            (_, "invalid_paths") => "Choose two different, nonempty files.",
            (_, "config_path_conflict") => "Stream files must be different from the settings file.",
            (_, "unknown_argument") => "Unknown argument",
            (_, "missing_path") => "Missing path for",
            (_, "error") => "Could not access or save data",
            (_, "retry") => "Retry",
            (_, "open_github") => "Open GitHub",
            (_, "help") => "Drag or use Alt + ↑ / ↓ to change priority.",
            _ => "",
        }
    }
}
