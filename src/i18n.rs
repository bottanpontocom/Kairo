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
            (Self::PtBr, "settings") => "Configurações",
            (Self::PtBr, "new_task") => "Adicionar uma tarefa...",
            (Self::PtBr, "add") => "+ Adicionar",
            (Self::PtBr, "empty") => "Nenhuma prioridade ainda.",
            (Self::PtBr, "ghosts") => "Sugestões anteriores",
            (Self::PtBr, "delete") => "Excluir tarefa",
            (Self::PtBr, "dismiss") => "Dispensar sugestão",
            (Self::PtBr, "drag") => "Arraste para reordenar",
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
            (Self::PtBr, "home_title") => "Seu espaço",
            (Self::PtBr, "home_hint") => "Vincule um arquivo ou crie uma lista em branco.",
            (Self::PtBr, "link_existing") => "Vincular arquivo existente",
            (Self::PtBr, "new_blank") => "Criar arquivo em branco",
            (Self::PtBr, "new_tab") => "Nova aba",
            (Self::PtBr, "close_tab") => "Fechar aba",
            (Self::PtBr, "language") => "Idioma",
            (Self::PtBr, "default_folder") => "Pasta padrão",
            (Self::PtBr, "invalid_folder") => "Escolha uma pasta padrão.",
            (Self::PtBr, "linked_files") => "Arquivos vinculados",
            (Self::PtBr, "file_exists") => "O arquivo já existe.",
            (Self::PtBr, "invalid_file_type") => "Escolha um arquivo JSON.",
            (Self::PtBr, "recurring") => "Recorrente",
            (Self::PtBr, "move_top") => "Mover para o topo",
            (Self::PtBr, "move_up") => "Mover para cima",
            (Self::PtBr, "move_down") => "Mover para baixo",
            (Self::PtBr, "move_bottom") => "Mover para o fim",
            (Self::PtBr, "delete_action") => "Excluir",
            (_, "today") => "Today",
            (_, "subtitle") => "YOUR DAY, IN ORDER",
            (_, "settings") => "Settings",
            (_, "new_task") => "Add a task...",
            (_, "add") => "+ Add",
            (_, "empty") => "No priorities yet.",
            (_, "ghosts") => "Ghost Suggestions",
            (_, "delete") => "Delete task",
            (_, "dismiss") => "Dismiss suggestion",
            (_, "drag") => "Drag to reorder",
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
            (_, "home_title") => "Your space",
            (_, "home_hint") => "Link a file or create a blank list.",
            (_, "link_existing") => "Link Existing File",
            (_, "new_blank") => "Create New Blank File",
            (_, "new_tab") => "New Tab",
            (_, "close_tab") => "Close tab",
            (_, "language") => "Language",
            (_, "default_folder") => "Default folder",
            (_, "invalid_folder") => "Choose a default folder.",
            (_, "linked_files") => "Linked files",
            (_, "file_exists") => "File already exists.",
            (_, "invalid_file_type") => "Choose a JSON file.",
            (_, "recurring") => "Recurring",
            (_, "move_top") => "Move to Top",
            (_, "move_up") => "Move Up",
            (_, "move_down") => "Move Down",
            (_, "move_bottom") => "Move to Bottom",
            (_, "delete_action") => "Delete",
            _ => "",
        }
    }
}
