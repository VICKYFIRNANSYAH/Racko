// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Muhammad Vicky Firnansyah (VICKYFIRNANSYAH). Additional terms: see NOTICE.

//! Every text of the window. A text missing in one language does not compile.

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Lang {
    #[default]
    En,
    Id,
    Ms,
    Es,
    Fr,
    De,
    Pt,
}

impl Lang {
    pub const ALL: [Lang; 7] = [Lang::En, Lang::Id, Lang::Ms, Lang::Es, Lang::Fr, Lang::De, Lang::Pt];

    pub fn code(self) -> &'static str {
        ["en", "id", "ms", "es", "fr", "de", "pt"][self as usize]
    }

    pub fn from_code(code: &str) -> Option<Lang> {
        Lang::ALL.into_iter().find(|l| l.code() == code)
    }

    pub fn name(self) -> &'static str {
        ["English", "Bahasa Indonesia", "Bahasa Melayu", "Español", "Français", "Deutsch", "Português"][self as usize]
    }

    pub fn decimal(self) -> char {
        match self {
            Lang::En | Lang::Ms => '.',
            _ => ',',
        }
    }
}

macro_rules! texts {
    ($($key:ident: [$($text:literal),+],)+) => {
        #[derive(Clone, Copy)]
        pub enum T { $($key),+ }

        impl T {
            pub fn get(self, lang: Lang) -> &'static str {
                let row: [&'static str; 7] = match self { $(T::$key => [$($text),+]),+ };
                row[lang as usize]
            }
        }
    };
}

// order: en, id, ms, es, fr, de, pt
texts! {
    Back: ["Back", "Kembali", "Kembali", "Atrás", "Précédent", "Zurück", "Voltar"],
    Forward: ["Forward", "Maju", "Maju", "Adelante", "Suivant", "Vorwärts", "Avançar"],
    Up: ["Up", "Naik", "Naik", "Subir", "Dossier parent", "Nach oben", "Acima"],
    Refresh: ["Refresh", "Muat ulang", "Muat semula", "Actualizar", "Actualiser", "Aktualisieren", "Atualizar"],
    NewTab: ["New tab", "Tab baru", "Tab baharu", "Nueva pestaña", "Nouvel onglet", "Neuer Tab", "Nova guia"],
    NewFolder: ["New folder", "Folder baru", "Folder baharu", "Nueva carpeta", "Nouveau dossier", "Neuer Ordner", "Nova pasta"],
    Search: ["Search this folder", "Cari di folder ini", "Cari dalam folder ini", "Buscar en esta carpeta", "Rechercher dans ce dossier", "Diesen Ordner durchsuchen", "Pesquisar nesta pasta"],
    Tools: ["Tools", "Alat", "Alatan", "Herramientas", "Outils", "Werkzeuge", "Ferramentas"],
    Settings: ["Settings", "Pengaturan", "Tetapan", "Ajustes", "Paramètres", "Einstellungen", "Configurações"],
    Favorites: ["Favorites", "Favorit", "Kegemaran", "Favoritos", "Favoris", "Favoriten", "Favoritos"],
    Locations: ["Locations", "Lokasi", "Lokasi", "Ubicaciones", "Emplacements", "Orte", "Locais"],
    Home: ["Home", "Beranda", "Laman utama", "Inicio", "Accueil", "Start", "Início"],
    Desktop: ["Desktop", "Desktop", "Desktop", "Escritorio", "Bureau", "Schreibtisch", "Área de trabalho"],
    Downloads: ["Downloads", "Unduhan", "Muat turun", "Descargas", "Téléchargements", "Downloads", "Downloads"],
    Documents: ["Documents", "Dokumen", "Dokumen", "Documentos", "Documents", "Dokumente", "Documentos"],
    Pictures: ["Pictures", "Gambar", "Gambar", "Imágenes", "Images", "Bilder", "Imagens"],
    Music: ["Music", "Musik", "Muzik", "Música", "Musique", "Musik", "Músicas"],
    Videos: ["Videos", "Video", "Video", "Vídeos", "Vidéos", "Videos", "Vídeos"],
    Name: ["Name", "Nama", "Nama", "Nombre", "Nom", "Name", "Nome"],
    Size: ["Size", "Ukuran", "Saiz", "Tamaño", "Taille", "Größe", "Tamanho"],
    Type: ["Type", "Jenis", "Jenis", "Tipo", "Type", "Typ", "Tipo"],
    Modified: ["Modified", "Diubah", "Diubah", "Modificado", "Modifié le", "Geändert", "Modificado"],
    Folder: ["Folder", "Folder", "Folder", "Carpeta", "Dossier", "Ordner", "Pasta"],
    File: ["File", "File", "Fail", "Archivo", "Fichier", "Datei", "Arquivo"],
    Open: ["Open", "Buka", "Buka", "Abrir", "Ouvrir", "Öffnen", "Abrir"],
    OpenTab: ["Open in new tab", "Buka di tab baru", "Buka di tab baharu", "Abrir en pestaña nueva", "Ouvrir dans un nouvel onglet", "In neuem Tab öffnen", "Abrir em nova guia"],
    Cut: ["Cut", "Potong", "Potong", "Cortar", "Couper", "Ausschneiden", "Recortar"],
    Copy: ["Copy", "Salin", "Salin", "Copiar", "Copier", "Kopieren", "Copiar"],
    Paste: ["Paste", "Tempel", "Tampal", "Pegar", "Coller", "Einfügen", "Colar"],
    Rename: ["Rename", "Ganti nama", "Namakan semula", "Cambiar nombre", "Renommer", "Umbenennen", "Renomear"],
    Delete: ["Move to Recycle Bin", "Pindahkan ke Recycle Bin", "Alih ke Tong Kitar Semula", "Mover a la papelera", "Mettre à la corbeille", "In den Papierkorb", "Mover para a lixeira"],
    CopyPath: ["Copy path", "Salin path", "Salin laluan", "Copiar ruta", "Copier le chemin", "Pfad kopieren", "Copiar caminho"],
    SelectAll: ["Select all", "Pilih semua", "Pilih semua", "Seleccionar todo", "Tout sélectionner", "Alles auswählen", "Selecionar tudo"],
    Cancel: ["Cancel", "Batal", "Batal", "Cancelar", "Annuler", "Abbrechen", "Cancelar"],
    Ok: ["OK", "OK", "OK", "Aceptar", "OK", "OK", "OK"],
    Close: ["Close", "Tutup", "Tutup", "Cerrar", "Fermer", "Schließen", "Fechar"],
    Items: ["items", "item", "item", "elementos", "éléments", "Elemente", "itens"],
    Selected: ["selected", "dipilih", "dipilih", "seleccionados", "sélectionnés", "ausgewählt", "selecionados"],
    Free: ["free", "kosong", "kosong", "libres", "libres", "frei", "livres"],
    Empty: ["This folder is empty.", "Folder ini kosong.", "Folder ini kosong.", "Esta carpeta está vacía.", "Ce dossier est vide.", "Dieser Ordner ist leer.", "Esta pasta está vazia."],
    Loading: ["Loading…", "Memuat…", "Memuatkan…", "Cargando…", "Chargement…", "Wird geladen…", "Carregando…"],
    Working: ["Working…", "Memproses…", "Memproses…", "Procesando…", "Traitement…", "Wird ausgeführt…", "Processando…"],
    BadName: ["That name can't be used.", "Nama itu tidak bisa dipakai.", "Nama itu tidak boleh digunakan.", "Ese nombre no se puede usar.", "Ce nom ne peut pas être utilisé.", "Dieser Name ist nicht möglich.", "Esse nome não pode ser usado."],
    NameTaken: ["That name already exists.", "Nama itu sudah ada.", "Nama itu sudah wujud.", "Ese nombre ya existe.", "Ce nom existe déjà.", "Dieser Name ist bereits vergeben.", "Esse nome já existe."],
    Theme: ["Theme", "Tema", "Tema", "Tema", "Thème", "Design", "Tema"],
    System: ["System", "Sistem", "Sistem", "Sistema", "Système", "System", "Sistema"],
    Light: ["Light", "Terang", "Cerah", "Claro", "Clair", "Hell", "Claro"],
    Dark: ["Dark", "Gelap", "Gelap", "Oscuro", "Sombre", "Dunkel", "Escuro"],
    Transparency: ["Transparency", "Transparansi", "Ketelusan", "Transparencia", "Transparence", "Transparenz", "Transparência"],
    Language: ["Language", "Bahasa", "Bahasa", "Idioma", "Langue", "Sprache", "Idioma"],
    ShowHidden: ["Show hidden files", "Tampilkan file tersembunyi", "Tunjukkan fail tersembunyi", "Mostrar archivos ocultos", "Afficher les fichiers cachés", "Versteckte Dateien anzeigen", "Mostrar arquivos ocultos"],
    About: ["© 2026 Muhammad Vicky Firnansyah (VICKYFIRNANSYAH) · GPL-3.0 · no warranty", "© 2026 Muhammad Vicky Firnansyah (VICKYFIRNANSYAH) · GPL-3.0 · tanpa jaminan", "© 2026 Muhammad Vicky Firnansyah (VICKYFIRNANSYAH) · GPL-3.0 · tanpa waranti", "© 2026 Muhammad Vicky Firnansyah (VICKYFIRNANSYAH) · GPL-3.0 · sin garantía", "© 2026 Muhammad Vicky Firnansyah (VICKYFIRNANSYAH) · GPL-3.0 · sans garantie", "© 2026 Muhammad Vicky Firnansyah (VICKYFIRNANSYAH) · GPL-3.0 · ohne Gewährleistung", "© 2026 Muhammad Vicky Firnansyah (VICKYFIRNANSYAH) · GPL-3.0 · sem garantia"],
    Undo: ["Undo", "Batalkan (undo)", "Buat asal", "Deshacer", "Annuler l’action", "Rückgängig", "Desfazer"],
    Pause: ["Pause", "Jeda", "Jeda", "Pausar", "Pause", "Anhalten", "Pausar"],
    Resume: ["Resume", "Lanjutkan", "Sambung", "Reanudar", "Reprendre", "Fortsetzen", "Retomar"],
    Preview: ["Preview (Alt+P)", "Pratinjau (Alt+P)", "Pratonton (Alt+P)", "Vista previa (Alt+P)", "Aperçu (Alt+P)", "Vorschau (Alt+P)", "Visualização (Alt+P)"],
    Details: ["Details", "Detail", "Butiran", "Detalles", "Détails", "Details", "Detalhes"],
    Thumbnails: ["Thumbnails", "Gambar mini", "Lakaran kecil", "Miniaturas", "Miniatures", "Miniaturansichten", "Miniaturas"],
    PickFile: ["Select a file to see it here.", "Pilih file untuk melihatnya di sini.", "Pilih fail untuk melihatnya di sini.", "Selecciona un archivo para verlo aquí.", "Sélectionnez un fichier pour le voir ici.", "Datei auswählen, um sie hier zu sehen.", "Selecione um arquivo para vê-lo aqui."],
    SearchTip: ["Enter: subfolders · Ctrl+Enter: all drives · *.pdf;*.jpg", "Enter: subfolder · Ctrl+Enter: semua drive · *.pdf;*.jpg", "Enter: subfolder · Ctrl+Enter: semua pemacu · *.pdf;*.jpg", "Enter: subcarpetas · Ctrl+Enter: todas las unidades · *.pdf;*.jpg", "Entrée : sous-dossiers · Ctrl+Entrée : tous les disques · *.pdf;*.jpg", "Enter: Unterordner · Strg+Enter: alle Laufwerke · *.pdf;*.jpg", "Enter: subpastas · Ctrl+Enter: todas as unidades · *.pdf;*.jpg"],
    Extract: ["Extract", "Ekstrak", "Ekstrak", "Extraer", "Extraire", "Entpacken", "Extrair"],
    Compress: ["Compress…", "Kompres…", "Mampatkan…", "Comprimir…", "Compresser…", "Komprimieren…", "Compactar…"],
    Password: ["Archive password", "Kata sandi arsip", "Kata laluan arkib", "Contraseña del archivo", "Mot de passe de l’archive", "Archiv-Kennwort", "Senha do arquivo"],
    ArchiveReadOnly: ["Archives can't be changed: extract first.", "Arsip tidak bisa diubah: ekstrak dulu.", "Arkib tidak boleh diubah: ekstrak dahulu.", "Los archivos comprimidos no se pueden cambiar: extrae primero.", "Les archives ne sont pas modifiables : extrayez d’abord.", "Archive sind nicht änderbar: zuerst entpacken.", "Arquivos compactados não podem ser alterados: extraia primeiro."],
    DiskMap: ["Disk map of this folder", "Peta disk folder ini", "Peta cakera folder ini", "Mapa de disco de esta carpeta", "Carte du disque de ce dossier", "Speicherkarte dieses Ordners", "Mapa de disco desta pasta"],
    Cleaner: ["Developer cleaner", "Pembersih developer", "Pembersih pembangun", "Limpiador para desarrolladores", "Nettoyeur développeur", "Entwickler-Bereinigung", "Limpador para desenvolvedores"],
    CleanerAbout: ["Finds target, node_modules and __pycache__ folders that can be built again.", "Mencari folder target, node_modules, dan __pycache__ yang bisa dibuat ulang.", "Mencari folder target, node_modules dan __pycache__ yang boleh dibina semula.", "Busca carpetas target, node_modules y __pycache__ que se pueden volver a generar.", "Trouve les dossiers target, node_modules et __pycache__ qui peuvent être recréés.", "Findet target-, node_modules- und __pycache__-Ordner, die neu erzeugt werden können.", "Encontra pastas target, node_modules e __pycache__ que podem ser recriadas."],
    Scan: ["Scan this folder", "Pindai folder ini", "Imbas folder ini", "Analizar esta carpeta", "Analyser ce dossier", "Diesen Ordner prüfen", "Analisar esta pasta"],
    NothingFound: ["Nothing to clean here.", "Tidak ada yang perlu dibersihkan.", "Tiada apa untuk dibersihkan.", "No hay nada que limpiar.", "Rien à nettoyer.", "Nichts zu bereinigen.", "Nada para limpar."],
}
