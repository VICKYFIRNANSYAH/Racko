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
    Pl,
}

impl Lang {
    pub const ALL: [Lang; 8] = [Lang::En, Lang::Id, Lang::Ms, Lang::Es, Lang::Fr, Lang::De, Lang::Pt, Lang::Pl];

    pub fn code(self) -> &'static str {
        ["en", "id", "ms", "es", "fr", "de", "pt", "pl"][self as usize]
    }

    pub fn from_code(code: &str) -> Option<Lang> {
        Lang::ALL.into_iter().find(|l| l.code() == code)
    }

    pub fn name(self) -> &'static str {
        ["English", "Bahasa Indonesia", "Bahasa Melayu", "Español", "Français", "Deutsch", "Português", "Polski"][self as usize]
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
                let row: [&'static str; 8] = match self { $(T::$key => [$($text),+]),+ };
                row[lang as usize]
            }
        }
    };
}

// order: en, id, ms, es, fr, de, pt, pl
texts! {
    Back: ["Back", "Kembali", "Kembali", "Atrás", "Précédent", "Zurück", "Voltar", "Wstecz"],
    Forward: ["Forward", "Maju", "Maju", "Adelante", "Suivant", "Vorwärts", "Avançar", "Dalej"],
    Up: ["Up", "Naik", "Naik", "Subir", "Dossier parent", "Nach oben", "Acima", "W górę"],
    Refresh: ["Refresh", "Muat ulang", "Muat semula", "Actualizar", "Actualiser", "Aktualisieren", "Atualizar", "Odśwież"],
    NewTab: ["New tab", "Tab baru", "Tab baharu", "Nueva pestaña", "Nouvel onglet", "Neuer Tab", "Nova guia", "Nowa karta"],
    NewFolder: ["New folder", "Folder baru", "Folder baharu", "Nueva carpeta", "Nouveau dossier", "Neuer Ordner", "Nova pasta", "Nowy folder"],
    Search: ["Search this folder", "Cari di folder ini", "Cari dalam folder ini", "Buscar en esta carpeta", "Rechercher dans ce dossier", "Diesen Ordner durchsuchen", "Pesquisar nesta pasta", "Szukaj w tym folderze"],
    Tools: ["Tools", "Alat", "Alatan", "Herramientas", "Outils", "Werkzeuge", "Ferramentas", "Narzędzia"],
    Settings: ["Settings", "Pengaturan", "Tetapan", "Ajustes", "Paramètres", "Einstellungen", "Configurações", "Ustawienia"],
    Favorites: ["Favorites", "Favorit", "Kegemaran", "Favoritos", "Favoris", "Favoriten", "Favoritos", "Ulubione"],
    Locations: ["Locations", "Lokasi", "Lokasi", "Ubicaciones", "Emplacements", "Orte", "Locais", "Lokalizacje"],
    Home: ["Home", "Beranda", "Laman utama", "Inicio", "Accueil", "Start", "Início", "Katalog domowy"],
    Desktop: ["Desktop", "Desktop", "Desktop", "Escritorio", "Bureau", "Schreibtisch", "Área de trabalho", "Pulpit"],
    Downloads: ["Downloads", "Unduhan", "Muat turun", "Descargas", "Téléchargements", "Downloads", "Downloads", "Pobrane"],
    Documents: ["Documents", "Dokumen", "Dokumen", "Documentos", "Documents", "Dokumente", "Documentos", "Dokumenty"],
    Pictures: ["Pictures", "Gambar", "Gambar", "Imágenes", "Images", "Bilder", "Imagens", "Obrazy"],
    Music: ["Music", "Musik", "Muzik", "Música", "Musique", "Musik", "Músicas", "Muzyka"],
    Videos: ["Videos", "Video", "Video", "Vídeos", "Vidéos", "Videos", "Vídeos", "Filmy"],
    Name: ["Name", "Nama", "Nama", "Nombre", "Nom", "Name", "Nome", "Nazwa"],
    Size: ["Size", "Ukuran", "Saiz", "Tamaño", "Taille", "Größe", "Tamanho", "Rozmiar"],
    Type: ["Type", "Jenis", "Jenis", "Tipo", "Type", "Typ", "Tipo", "Typ"],
    Modified: ["Modified", "Diubah", "Diubah", "Modificado", "Modifié le", "Geändert", "Modificado", "Zmodyfikowano"],
    Folder: ["Folder", "Folder", "Folder", "Carpeta", "Dossier", "Ordner", "Pasta", "Folder"],
    File: ["File", "File", "Fail", "Archivo", "Fichier", "Datei", "Arquivo", "Plik"],
    Open: ["Open", "Buka", "Buka", "Abrir", "Ouvrir", "Öffnen", "Abrir", "Otwórz"],
    OpenTab: ["Open in new tab", "Buka di tab baru", "Buka di tab baharu", "Abrir en pestaña nueva", "Ouvrir dans un nouvel onglet", "In neuem Tab öffnen", "Abrir em nova guia", "Otwórz w nowej karcie"],
    Cut: ["Cut", "Potong", "Potong", "Cortar", "Couper", "Ausschneiden", "Recortar", "Wytnij"],
    Copy: ["Copy", "Salin", "Salin", "Copiar", "Copier", "Kopieren", "Copiar", "Kopiuj"],
    Paste: ["Paste", "Tempel", "Tampal", "Pegar", "Coller", "Einfügen", "Colar", "Wklej"],
    Rename: ["Rename", "Ganti nama", "Namakan semula", "Cambiar nombre", "Renommer", "Umbenennen", "Renomear", "Zmień nazwę"],
    Delete: ["Move to Recycle Bin", "Pindahkan ke Recycle Bin", "Alih ke Tong Kitar Semula", "Mover a la papelera", "Mettre à la corbeille", "In den Papierkorb", "Mover para a lixeira", "Przenieś do Kosza"],
    CopyPath: ["Copy path", "Salin path", "Salin laluan", "Copiar ruta", "Copier le chemin", "Pfad kopieren", "Copiar caminho", "Kopiuj ścieżkę"],
    SelectAll: ["Select all", "Pilih semua", "Pilih semua", "Seleccionar todo", "Tout sélectionner", "Alles auswählen", "Selecionar tudo", "Zaznacz wszystko"],
    Cancel: ["Cancel", "Batal", "Batal", "Cancelar", "Annuler", "Abbrechen", "Cancelar", "Anuluj"],
    Ok: ["OK", "OK", "OK", "Aceptar", "OK", "OK", "OK", "OK"],
    Close: ["Close", "Tutup", "Tutup", "Cerrar", "Fermer", "Schließen", "Fechar", "Zamknij"],
    Items: ["items", "item", "item", "elementos", "éléments", "Elemente", "itens", "elementów"],
    Selected: ["selected", "dipilih", "dipilih", "seleccionados", "sélectionnés", "ausgewählt", "selecionados", "zaznaczone"],
    Free: ["free", "kosong", "kosong", "libres", "libres", "frei", "livres", "wolne"],
    Empty: ["This folder is empty.", "Folder ini kosong.", "Folder ini kosong.", "Esta carpeta está vacía.", "Ce dossier est vide.", "Dieser Ordner ist leer.", "Esta pasta está vazia.", "Ten folder jest pusty."],
    Loading: ["Loading…", "Memuat…", "Memuatkan…", "Cargando…", "Chargement…", "Wird geladen…", "Carregando…", "Wczytywanie…"],
    Working: ["Working…", "Memproses…", "Memproses…", "Procesando…", "Traitement…", "Wird ausgeführt…", "Processando…", "Przetwarzanie…"],
    BadName: ["That name can't be used.", "Nama itu tidak bisa dipakai.", "Nama itu tidak boleh digunakan.", "Ese nombre no se puede usar.", "Ce nom ne peut pas être utilisé.", "Dieser Name ist nicht möglich.", "Esse nome não pode ser usado.", "Tej nazwy nie można użyć."],
    NameTaken: ["That name already exists.", "Nama itu sudah ada.", "Nama itu sudah wujud.", "Ese nombre ya existe.", "Ce nom existe déjà.", "Dieser Name ist bereits vergeben.", "Esse nome já existe.", "Ta nazwa już istnieje."],
    Theme: ["Theme", "Tema", "Tema", "Tema", "Thème", "Design", "Tema", "Motyw"],
    System: ["System", "Sistem", "Sistem", "Sistema", "Système", "System", "Sistema", "Systemowy"],
    Light: ["Light", "Terang", "Cerah", "Claro", "Clair", "Hell", "Claro", "Jasny"],
    Dark: ["Dark", "Gelap", "Gelap", "Oscuro", "Sombre", "Dunkel", "Escuro", "Ciemny"],
    Transparency: ["Transparency", "Transparansi", "Ketelusan", "Transparencia", "Transparence", "Transparenz", "Transparência", "Przezroczystość"],
    Language: ["Language", "Bahasa", "Bahasa", "Idioma", "Langue", "Sprache", "Idioma", "Język"],
    ShowHidden: ["Show hidden files", "Tampilkan file tersembunyi", "Tunjukkan fail tersembunyi", "Mostrar archivos ocultos", "Afficher les fichiers cachés", "Versteckte Dateien anzeigen", "Mostrar arquivos ocultos", "Pokaż ukryte pliki"],
    Undo: ["Undo", "Batalkan (undo)", "Buat asal", "Deshacer", "Annuler l’action", "Rückgängig", "Desfazer", "Cofnij"],
    Pause: ["Pause", "Jeda", "Jeda", "Pausar", "Pause", "Anhalten", "Pausar", "Wstrzymaj"],
    Resume: ["Resume", "Lanjutkan", "Sambung", "Reanudar", "Reprendre", "Fortsetzen", "Retomar", "Wznów"],
    Preview: ["Preview (Alt+P)", "Pratinjau (Alt+P)", "Pratonton (Alt+P)", "Vista previa (Alt+P)", "Aperçu (Alt+P)", "Vorschau (Alt+P)", "Visualização (Alt+P)", "Podgląd (Alt+P)"],
    Details: ["Details", "Detail", "Butiran", "Detalles", "Détails", "Details", "Detalhes", "Szczegóły"],
    Thumbnails: ["Thumbnails", "Gambar mini", "Lakaran kecil", "Miniaturas", "Miniatures", "Miniaturansichten", "Miniaturas", "Miniatury"],
    PickFile: ["Select a file to see it here.", "Pilih file untuk melihatnya di sini.", "Pilih fail untuk melihatnya di sini.", "Selecciona un archivo para verlo aquí.", "Sélectionnez un fichier pour le voir ici.", "Datei auswählen, um sie hier zu sehen.", "Selecione um arquivo para vê-lo aqui.", "Wybierz plik, aby go tu zobaczyć."],
    SearchTip: ["Enter: subfolders · Ctrl+Enter: all drives · *.pdf;*.jpg", "Enter: subfolder · Ctrl+Enter: semua drive · *.pdf;*.jpg", "Enter: subfolder · Ctrl+Enter: semua pemacu · *.pdf;*.jpg", "Enter: subcarpetas · Ctrl+Enter: todas las unidades · *.pdf;*.jpg", "Entrée : sous-dossiers · Ctrl+Entrée : tous les disques · *.pdf;*.jpg", "Enter: Unterordner · Strg+Enter: alle Laufwerke · *.pdf;*.jpg", "Enter: subpastas · Ctrl+Enter: todas as unidades · *.pdf;*.jpg", "Enter: podfoldery · Ctrl+Enter: wszystkie dyski · *.pdf;*.jpg"],
    Extract: ["Extract", "Ekstrak", "Ekstrak", "Extraer", "Extraire", "Entpacken", "Extrair", "Wyodrębnij"],
    Compress: ["Compress…", "Kompres…", "Mampatkan…", "Comprimir…", "Compresser…", "Komprimieren…", "Compactar…", "Skompresuj…"],
    Password: ["Archive password", "Kata sandi arsip", "Kata laluan arkib", "Contraseña del archivo", "Mot de passe de l’archive", "Archiv-Kennwort", "Senha do arquivo", "Hasło archiwum"],
    DeviceReadOnly: ["Nothing on a phone or camera is deleted or renamed here.", "File di HP atau kamera tidak bisa dihapus atau diganti nama dari sini.", "Fail pada telefon atau kamera tidak boleh dipadam atau dinamakan semula di sini.", "Desde aquí no se borra ni se renombra nada del teléfono o la cámara.", "Rien n’est supprimé ni renommé ici sur un téléphone ou un appareil photo.", "Auf Telefon oder Kamera wird hier nichts gelöscht oder umbenannt.", "Nada do telefone ou da câmera é apagado ou renomeado por aqui.", "Na telefonie ani aparacie nic nie jest tu usuwane ani przemianowywane."],
    ArchiveReadOnly: ["Archives can't be changed: extract first.", "Arsip tidak bisa diubah: ekstrak dulu.", "Arkib tidak boleh diubah: ekstrak dahulu.", "Los archivos comprimidos no se pueden cambiar: extrae primero.", "Les archives ne sont pas modifiables : extrayez d’abord.", "Archive sind nicht änderbar: zuerst entpacken.", "Arquivos compactados não podem ser alterados: extraia primeiro.", "Archiwów nie można zmieniać: najpierw wyodrębnij."],
    DiskMap: ["Disk map of this folder", "Peta disk folder ini", "Peta cakera folder ini", "Mapa de disco de esta carpeta", "Carte du disque de ce dossier", "Speicherkarte dieses Ordners", "Mapa de disco desta pasta", "Mapa dysku tego folderu"],
    Split: ["Split view (F3)", "Tampilan terbagi (F3)", "Paparan terbahagi (F3)", "Vista dividida (F3)", "Vue partagée (F3)", "Geteilte Ansicht (F3)", "Vista dividida (F3)", "Widok podzielony (F3)"],
    AddFavorite: ["Add to favorites", "Tambahkan ke favorit", "Tambah ke kegemaran", "Añadir a favoritos", "Ajouter aux favoris", "Zu Favoriten hinzufügen", "Adicionar aos favoritos", "Dodaj do ulubionych"],
    RemoveFavorite: ["Remove from favorites", "Hapus dari favorit", "Buang daripada kegemaran", "Quitar de favoritos", "Retirer des favoris", "Aus Favoriten entfernen", "Remover dos favoritos", "Usuń z ulubionych"],
    Pin: ["Pin tab", "Sematkan tab", "Pin tab", "Fijar pestaña", "Épingler l’onglet", "Tab anheften", "Fixar guia", "Przypnij kartę"],
    Unpin: ["Unpin tab", "Lepas sematan", "Nyahpin tab", "Desfijar pestaña", "Détacher l’onglet", "Tab lösen", "Desafixar guia", "Odepnij kartę"],
    CloseTab: ["Close tab", "Tutup tab", "Tutup tab", "Cerrar pestaña", "Fermer l’onglet", "Tab schließen", "Fechar guia", "Zamknij kartę"],
    Bin: ["Recycle Bin", "Recycle Bin", "Tong Kitar Semula", "Papelera", "Corbeille", "Papierkorb", "Lixeira", "Kosz"],
    FolderSizes: ["Calculate folder sizes", "Hitung ukuran folder", "Kira saiz folder", "Calcular tamaño de carpetas", "Calculer la taille des dossiers", "Ordnergrößen berechnen", "Calcular tamanho das pastas", "Oblicz rozmiary folderów"],
    StartAtLogin: ["Start Racko when I sign in", "Jalankan Racko saat masuk komputer", "Mulakan Racko apabila log masuk", "Abrir Racko al iniciar sesión", "Lancer Racko à l’ouverture de session", "Racko bei der Anmeldung starten", "Iniciar o Racko ao entrar", "Uruchamiaj Racko po zalogowaniu"],
    VirusTotal: ["Check on VirusTotal", "Cek di VirusTotal", "Semak di VirusTotal", "Comprobar en VirusTotal", "Vérifier sur VirusTotal", "Auf VirusTotal prüfen", "Verificar no VirusTotal", "Sprawdź w VirusTotal"],
    WindowsMenu: ["Windows menu…", "Menu Windows…", "Menu Windows…", "Menú de Windows…", "Menu Windows…", "Windows-Menü…", "Menu do Windows…", "Menu Windows…"],
    KeepInTray: ["Keep in the tray when closed", "Tetap di tray saat ditutup", "Kekal di dulang apabila ditutup", "Mantener en la bandeja al cerrar", "Garder dans la zone de notification à la fermeture", "Beim Schließen im Infobereich behalten", "Manter na bandeja ao fechar", "Po zamknięciu zostaw w zasobniku"],
    Quit: ["Quit", "Keluar", "Keluar", "Salir", "Quitter", "Beenden", "Sair", "Zakończ"],
    Today: ["Today", "Hari ini", "Hari ini", "Hoy", "Aujourd’hui", "Heute", "Hoje", "Dzisiaj"],
    Yesterday: ["Yesterday", "Kemarin", "Semalam", "Ayer", "Hier", "Gestern", "Ontem", "Wczoraj"],
    DiskMapAbout: ["See which folders and files take the most room.", "Lihat folder dan file mana yang paling memakan tempat.", "Lihat folder dan fail mana yang paling banyak guna ruang.", "Mira qué carpetas y archivos ocupan más espacio.", "Voyez quels dossiers et fichiers prennent le plus de place.", "Zeigt, welche Ordner und Dateien am meisten Platz belegen.", "Veja quais pastas e arquivos ocupam mais espaço.", "Zobacz, które foldery i pliki zajmują najwięcej miejsca."],
    Used: ["used", "terpakai", "digunakan", "usado", "utilisé", "belegt", "usado", "zajęte"],
    Found: ["found", "ditemukan", "dijumpai", "encontrados", "trouvé(s)", "gefunden", "encontrados", "znaleziono"],
    Copying: ["Copying", "Menyalin", "Menyalin", "Copiando", "Copie", "Kopieren", "Copiando", "Kopiowanie"],
    Moving: ["Moving", "Memindahkan", "Memindahkan", "Moviendo", "Déplacement", "Verschieben", "Movendo", "Przenoszenie"],
    Deleting: ["Moving to Recycle Bin", "Memindahkan ke Recycle Bin", "Mengalih ke Tong Kitar Semula", "Moviendo a la papelera", "Mise à la corbeille", "In den Papierkorb verschieben", "Movendo para a lixeira", "Przenoszenie do Kosza"],
    Extracting: ["Extracting", "Mengekstrak", "Mengekstrak", "Extrayendo", "Extraction", "Entpacken", "Extraindo", "Wyodrębnianie"],
    Compressing: ["Compressing", "Mengompres", "Memampatkan", "Comprimiendo", "Compression", "Komprimieren", "Compactando", "Kompresowanie"],
    Undoing: ["Undoing", "Membatalkan", "Membuat asal", "Deshaciendo", "Annulation", "Rückgängig machen", "Desfazendo", "Cofanie"],
    Paused: ["Paused", "Dijeda", "Dijeda", "En pausa", "En pause", "Angehalten", "Pausado", "Wstrzymano"],
    Cancelling: ["Cancelling…", "Membatalkan…", "Membatalkan…", "Cancelando…", "Annulation…", "Wird abgebrochen…", "Cancelando…", "Anulowanie…"],
    Waiting: ["waiting", "menunggu", "menunggu", "en espera", "en attente", "wartend", "aguardando", "oczekuje"],
    TimeLeft: ["left", "tersisa", "lagi", "restante", "restantes", "verbleibend", "restantes", "pozostało"],
    Busy: ["Wait until the current task is done.", "Tunggu sampai proses yang berjalan selesai.", "Tunggu sehingga proses semasa selesai.", "Espera a que termine la tarea actual.", "Attendez la fin de l’opération en cours.", "Bitte warten, bis der laufende Vorgang fertig ist.", "Aguarde a tarefa atual terminar.", "Poczekaj na zakończenie bieżącego zadania."],
    CloseBusy: ["Files are still being worked on. Closing now stops the work.", "File masih diproses. Menutup sekarang akan menghentikan prosesnya.", "Fail masih diproses. Menutup sekarang akan menghentikan proses.", "Aún se están procesando archivos. Cerrar ahora detiene la tarea.", "Des fichiers sont encore en cours de traitement. Fermer arrête l’opération.", "Dateien werden noch bearbeitet. Schließen bricht den Vorgang ab.", "Arquivos ainda estão sendo processados. Fechar agora interrompe a tarefa.", "Pliki są jeszcze przetwarzane. Zamknięcie przerwie zadanie."],
    StopAndClose: ["Stop and close", "Hentikan dan tutup", "Henti dan tutup", "Detener y cerrar", "Arrêter et fermer", "Abbrechen und schließen", "Parar e fechar", "Przerwij i zamknij"],
    KeepGoing: ["Keep going", "Lanjutkan proses", "Teruskan", "Seguir", "Continuer", "Weiterarbeiten", "Continuar", "Kontynuuj"],
    Cleaner: ["Developer cleaner", "Pembersih developer", "Pembersih pembangun", "Limpiador para desarrolladores", "Nettoyeur développeur", "Entwickler-Bereinigung", "Limpador para desenvolvedores", "Czyszczenie dla programistów"],
    CleanerAbout: ["Finds target, node_modules and __pycache__ folders that can be built again.", "Mencari folder target, node_modules, dan __pycache__ yang bisa dibuat ulang.", "Mencari folder target, node_modules dan __pycache__ yang boleh dibina semula.", "Busca carpetas target, node_modules y __pycache__ que se pueden volver a generar.", "Trouve les dossiers target, node_modules et __pycache__ qui peuvent être recréés.", "Findet target-, node_modules- und __pycache__-Ordner, die neu erzeugt werden können.", "Encontra pastas target, node_modules e __pycache__ que podem ser recriadas.", "Znajduje foldery target, node_modules i __pycache__, które można zbudować od nowa."],
    Scan: ["Scan this folder", "Pindai folder ini", "Imbas folder ini", "Analizar esta carpeta", "Analyser ce dossier", "Diesen Ordner prüfen", "Analisar esta pasta", "Przeskanuj ten folder"],
    NothingFound: ["Nothing to clean here.", "Tidak ada yang perlu dibersihkan.", "Tiada apa untuk dibersihkan.", "No hay nada que limpiar.", "Rien à nettoyer.", "Nichts zu bereinigen.", "Nada para limpar.", "Nie ma tu nic do czyszczenia."],
}
