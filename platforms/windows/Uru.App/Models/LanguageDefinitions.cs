/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * Contact: https://github.com/saleesh4u
 */

namespace UruApp.Models
{
    public static class LanguageDefinitions
    {
        public static string GetEnglishInternational() =>
@"{
  ""_LanguageCode"": ""en-INT"",
  ""_LanguageDisplayName"": ""English (International)"",
  ""_LanguageNativeName"": ""English (Intl)"",

  ""App_Title"": ""URU - Universal aRchiving Utility"",
  ""Menu_File"": ""_File"",
  ""Menu_File_OpenArchive"": ""_Open Archive..."",
  ""Menu_File_NewArchive"": ""_New Archive / Compress..."",
  ""Menu_File_Exit"": ""E_xit"",

  ""Menu_Edit"": ""_Edit"",
  ""Menu_Edit_SelectAll"": ""Select _All"",
  ""Menu_Edit_InvertSelection"": ""_Invert Selection"",
  ""Menu_Edit_Copy"": ""_Copy"",
  ""Menu_Edit_Cut"": ""Cu_t"",
  ""Menu_Edit_Paste"": ""_Paste"",
  ""Menu_Edit_Delete"": ""_Delete"",

  ""Menu_View"": ""_View"",
  ""Menu_View_FolderTree"": ""Show _Folder Tree"",
  ""Menu_View_TwoPanels"": ""_Two Panels (Dual-Pane View)"",
  ""Menu_View_Toolbars"": ""_Toolbars"",
  ""Menu_View_Themes"": ""_Themes & Accents"",
  ""Menu_View_SortBy"": ""_Sort Files By"",
  ""Menu_View_Refresh"": ""_Refresh"",

  ""Menu_Tools"": ""_Tools"",
  ""Menu_Tools_Plugins"": ""_Plugins & Hardware Acceleration Packs..."",
  ""Menu_Tools_Benchmark"": ""_Hardware Benchmark & Telemetry"",
  ""Menu_Tools_Entropy"": ""_Shannon Entropy Audit"",
  ""Menu_Tools_Test"": ""_Test Archive Integrity"",
  ""Menu_Tools_Options"": ""_Options & Preferences..."",

  ""Menu_Help"": ""_Help"",
  ""Menu_Help_Guide"": ""_Compression & Format Knowledge Centre..."",
  ""Menu_Help_Contents"": ""_Contents / Quick Reference"",
  ""Menu_Help_About"": ""_About URU..."",

  ""Toolbar_Add"": ""Add"",
  ""Toolbar_Extract"": ""Extract"",
  ""Toolbar_Test"": ""Test"",
  ""Toolbar_View"": ""View"",
  ""Toolbar_Delete"": ""Delete"",
  ""Toolbar_Benchmark"": ""Benchmark"",
  ""Toolbar_Entropy"": ""Entropy"",
  ""Toolbar_Info"": ""Info"",
  ""Toolbar_Settings"": ""Settings"",

  ""Header_Name"": ""Name"",
  ""Header_Size"": ""Size"",
  ""Header_PackedSize"": ""Packed Size"",
  ""Header_Ratio"": ""Ratio"",
  ""Header_Modified"": ""Modified"",
  ""Header_Method"": ""Method"",
  ""Header_Attributes"": ""Attributes"",
  ""Header_CrcHash"": ""CRC / Hash"",

  ""Settings_Title"": ""Options & Preferences"",
  ""Settings_Tab_General"": ""General"",
  ""Settings_Tab_Integration"": ""Integration"",
  ""Settings_Tab_Folders"": ""Folders"",
  ""Settings_Tab_Editor"": ""Editor"",
  ""Settings_Tab_Settings"": ""Settings"",
  ""Settings_Tab_Security"": ""Security"",
  ""Settings_Tab_Plugins"": ""Plugins"",
  ""Settings_Tab_Language"": ""Language"",
  ""Settings_Language_Prompt"": ""Select Interface Language:"",

  ""Btn_OK"": ""OK"",
  ""Btn_Cancel"": ""Cancel"",
  ""Btn_Apply"": ""Apply"",
  ""Btn_Close"": ""Close""
}";

        public static string GetEnglish() =>
@"{
  ""_LanguageCode"": ""en-US"",
  ""_LanguageDisplayName"": ""English (United States)"",
  ""_LanguageNativeName"": ""English"",

  ""App_Title"": ""URU - Universal aRchiving Utility"",
  ""Menu_File"": ""_File"",
  ""Menu_File_OpenArchive"": ""_Open Archive..."",
  ""Menu_File_NewArchive"": ""_New Archive / Compress..."",
  ""Menu_File_Exit"": ""E_xit"",

  ""Menu_Edit"": ""_Edit"",
  ""Menu_Edit_SelectAll"": ""Select _All"",
  ""Menu_Edit_InvertSelection"": ""_Invert Selection"",
  ""Menu_Edit_Copy"": ""_Copy"",
  ""Menu_Edit_Cut"": ""Cu_t"",
  ""Menu_Edit_Paste"": ""_Paste"",
  ""Menu_Edit_Delete"": ""_Delete"",

  ""Menu_View"": ""_View"",
  ""Menu_View_FolderTree"": ""Show _Folder Tree"",
  ""Menu_View_TwoPanels"": ""_Two Panels (Dual-Pane View)"",
  ""Menu_View_Toolbars"": ""_Toolbars"",
  ""Menu_View_Themes"": ""_Themes & Accents"",
  ""Menu_View_SortBy"": ""_Sort Files By"",
  ""Menu_View_Refresh"": ""_Refresh"",

  ""Menu_Tools"": ""_Tools"",
  ""Menu_Tools_Plugins"": ""_Plugins & Hardware Acceleration Packs..."",
  ""Menu_Tools_Benchmark"": ""_Hardware Benchmark & Telemetry"",
  ""Menu_Tools_Entropy"": ""_Shannon Entropy Audit"",
  ""Menu_Tools_Test"": ""_Test Archive Integrity"",
  ""Menu_Tools_Options"": ""_Options & Preferences..."",

  ""Menu_Help"": ""_Help"",
  ""Menu_Help_Guide"": ""_Compression & Format Knowledge Center..."",
  ""Menu_Help_Contents"": ""_Contents / Quick Reference"",
  ""Menu_Help_About"": ""_About URU..."",

  ""Toolbar_Add"": ""Add"",
  ""Toolbar_Extract"": ""Extract"",
  ""Toolbar_Test"": ""Test"",
  ""Toolbar_View"": ""View"",
  ""Toolbar_Delete"": ""Delete"",
  ""Toolbar_Benchmark"": ""Benchmark"",
  ""Toolbar_Entropy"": ""Entropy"",
  ""Toolbar_Info"": ""Info"",
  ""Toolbar_Settings"": ""Settings"",

  ""Header_Name"": ""Name"",
  ""Header_Size"": ""Size"",
  ""Header_PackedSize"": ""Packed Size"",
  ""Header_Ratio"": ""Ratio"",
  ""Header_Modified"": ""Modified"",
  ""Header_Method"": ""Method"",
  ""Header_Attributes"": ""Attributes"",
  ""Header_CrcHash"": ""CRC / Hash"",

  ""Settings_Title"": ""Options & Preferences"",
  ""Settings_Tab_General"": ""General"",
  ""Settings_Tab_Integration"": ""Integration"",
  ""Settings_Tab_Folders"": ""Folders"",
  ""Settings_Tab_Editor"": ""Editor"",
  ""Settings_Tab_Settings"": ""Settings"",
  ""Settings_Tab_Security"": ""Security"",
  ""Settings_Tab_Plugins"": ""Plugins"",
  ""Settings_Tab_Language"": ""Language"",
  ""Settings_Language_Prompt"": ""Select Interface Language:"",

  ""Btn_OK"": ""OK"",
  ""Btn_Cancel"": ""Cancel"",
  ""Btn_Apply"": ""Apply"",
  ""Btn_Close"": ""Close""
}";

        public static string GetSpanish() =>
@"{
  ""_LanguageCode"": ""es-ES"",
  ""_LanguageDisplayName"": ""Spanish (Español)"",
  ""_LanguageNativeName"": ""Español"",

  ""App_Title"": ""Suite de Compresión URU"",
  ""Menu_File"": ""_Archivo"",
  ""Menu_File_OpenArchive"": ""_Abrir Archivo..."",
  ""Menu_File_NewArchive"": ""_Nuevo Archivo / Comprimir..."",
  ""Menu_File_Exit"": ""_Salir"",

  ""Menu_Edit"": ""_Editar"",
  ""Menu_Edit_SelectAll"": ""Seleccionar _Todo"",
  ""Menu_Edit_InvertSelection"": ""_Invertir Selección"",
  ""Menu_Edit_Copy"": ""_Copiar"",
  ""Menu_Edit_Cut"": ""Cor_tar"",
  ""Menu_Edit_Paste"": ""_Pegar"",
  ""Menu_Edit_Delete"": ""_Eliminar"",

  ""Menu_View"": ""_Ver"",
  ""Menu_View_FolderTree"": ""Mostrar Árbol de _Carpetas"",
  ""Menu_View_TwoPanels"": ""_Dos Paneles (Vista Dual)"",
  ""Menu_View_Toolbars"": ""_Barras de Herramientas"",
  ""Menu_View_Themes"": ""_Temas y Colores"",
  ""Menu_View_SortBy"": ""_Ordenar Archivos Por"",
  ""Menu_View_Refresh"": ""_Actualizar"",

  ""Menu_Tools"": ""_Herramientas"",
  ""Menu_Tools_Plugins"": ""_Plugins y Aceleración por Hardware..."",
  ""Menu_Tools_Benchmark"": ""_Rendimiento del Hardware (Benchmark)"",
  ""Menu_Tools_Entropy"": ""_Auditoría de Entropía de Shannon"",
  ""Menu_Tools_Test"": ""_Probar Integridad del Archivo"",
  ""Menu_Tools_Options"": ""_Opciones y Preferencias..."",

  ""Menu_Help"": ""_Ayuda"",
  ""Menu_Help_Guide"": ""_Centro de Conocimiento de Compresión..."",
  ""Menu_Help_Contents"": ""_Contenidos / Referencia Rápida"",
  ""Menu_Help_About"": ""_Acerca de URU..."",

  ""Toolbar_Add"": ""Añadir"",
  ""Toolbar_Extract"": ""Extraer"",
  ""Toolbar_Test"": ""Probar"",
  ""Toolbar_View"": ""Ver"",
  ""Toolbar_Delete"": ""Borrar"",
  ""Toolbar_Benchmark"": ""Rendimiento"",
  ""Toolbar_Entropy"": ""Entropía"",
  ""Toolbar_Info"": ""Info"",
  ""Toolbar_Settings"": ""Opciones"",

  ""Header_Name"": ""Nombre"",
  ""Header_Size"": ""Tamaño"",
  ""Header_PackedSize"": ""Comprimido"",
  ""Header_Ratio"": ""Ratio"",
  ""Header_Modified"": ""Modificado"",
  ""Header_Method"": ""Método"",
  ""Header_Attributes"": ""Atributos"",
  ""Header_CrcHash"": ""CRC / Hash"",

  ""Settings_Title"": ""Opciones y Preferencias"",
  ""Settings_Tab_General"": ""General"",
  ""Settings_Tab_Integration"": ""Integración"",
  ""Settings_Tab_Folders"": ""Carpetas"",
  ""Settings_Tab_Editor"": ""Editor"",
  ""Settings_Tab_Settings"": ""Configuración"",
  ""Settings_Tab_Security"": ""Seguridad"",
  ""Settings_Tab_Plugins"": ""Plugins"",
  ""Settings_Tab_Language"": ""Idioma"",
  ""Settings_Language_Prompt"": ""Seleccionar Idioma de la Interfaz:"",

  ""Btn_OK"": ""Aceptar"",
  ""Btn_Cancel"": ""Cancelar"",
  ""Btn_Apply"": ""Aplicar"",
  ""Btn_Close"": ""Cerrar""
}";

        public static string GetGerman() =>
@"{
  ""_LanguageCode"": ""de-DE"",
  ""_LanguageDisplayName"": ""German (Deutsch)"",
  ""_LanguageNativeName"": ""Deutsch"",

  ""App_Title"": ""URU Archivierungs-Suite"",
  ""Menu_File"": ""_Datei"",
  ""Menu_File_OpenArchive"": ""Archiv _öffnen..."",
  ""Menu_File_NewArchive"": ""_Neues Archiv / Komprimieren..."",
  ""Menu_File_Exit"": ""_Beenden"",

  ""Menu_Edit"": ""_Bearbeiten"",
  ""Menu_Edit_SelectAll"": ""_Alles auswählen"",
  ""Menu_Edit_InvertSelection"": ""Auswahl _umkehren"",
  ""Menu_Edit_Copy"": ""_Kopieren"",
  ""Menu_Edit_Cut"": ""_Ausschneiden"",
  ""Menu_Edit_Paste"": ""_Einfügen"",
  ""Menu_Edit_Delete"": ""_Löschen"",

  ""Menu_View"": ""_Ansicht"",
  ""Menu_View_FolderTree"": ""_Ordnerstruktur anzeigen"",
  ""Menu_View_TwoPanels"": ""_Zwei Fenster (Dual-Pane)"",
  ""Menu_View_Toolbars"": ""_Symbolleisten"",
  ""Menu_View_Themes"": ""_Farbschemata & Designs"",
  ""Menu_View_SortBy"": ""Dateien _sortieren nach"",
  ""Menu_View_Refresh"": ""_Aktualisieren"",

  ""Menu_Tools"": ""_Extras"",
  ""Menu_Tools_Plugins"": ""_Plugins & Hardware-Beschleunigung..."",
  ""Menu_Tools_Benchmark"": ""_Hardware-Benchmark & Telemetrie"",
  ""Menu_Tools_Entropy"": ""_Shannon-Entropie-Prüfung"",
  ""Menu_Tools_Test"": ""Archivintegrität _testen"",
  ""Menu_Tools_Options"": ""_Optionen & Einstellungen..."",

  ""Menu_Help"": ""_Hilfe"",
  ""Menu_Help_Guide"": ""_Wissenszentrum für Komprimierung..."",
  ""Menu_Help_Contents"": ""_Inhalt / Schnellübersicht"",
  ""Menu_Help_About"": ""_Über URU..."",

  ""Toolbar_Add"": ""Hinzufügen"",
  ""Toolbar_Extract"": ""Entpacken"",
  ""Toolbar_Test"": ""Testen"",
  ""Toolbar_View"": ""Anzeigen"",
  ""Toolbar_Delete"": ""Löschen"",
  ""Toolbar_Benchmark"": ""Benchmark"",
  ""Toolbar_Entropy"": ""Entropie"",
  ""Toolbar_Info"": ""Info"",
  ""Toolbar_Settings"": ""Optionen"",

  ""Header_Name"": ""Name"",
  ""Header_Size"": ""Größe"",
  ""Header_PackedSize"": ""Gepackt"",
  ""Header_Ratio"": ""Verhältnis"",
  ""Header_Modified"": ""Geändert am"",
  ""Header_Method"": ""Methode"",
  ""Header_Attributes"": ""Attribute"",
  ""Header_CrcHash"": ""CRC / Prüfsumme"",

  ""Settings_Title"": ""Optionen & Einstellungen"",
  ""Settings_Tab_General"": ""Allgemein"",
  ""Settings_Tab_Integration"": ""Integration"",
  ""Settings_Tab_Folders"": ""Ordner"",
  ""Settings_Tab_Editor"": ""Editor"",
  ""Settings_Tab_Settings"": ""Einstellungen"",
  ""Settings_Tab_Security"": ""Sicherheit"",
  ""Settings_Tab_Plugins"": ""Plugins"",
  ""Settings_Tab_Language"": ""Sprache"",
  ""Settings_Language_Prompt"": ""Benutzeroberflächen-Sprache wählen:"",

  ""Btn_OK"": ""OK"",
  ""Btn_Cancel"": ""Abbrechen"",
  ""Btn_Apply"": ""Übernehmen"",
  ""Btn_Close"": ""Schließen""
}";

        public static string GetFrench() =>
@"{
  ""_LanguageCode"": ""fr-FR"",
  ""_LanguageDisplayName"": ""French (Français)"",
  ""_LanguageNativeName"": ""Français"",

  ""App_Title"": ""Suite d'Archivage URU"",
  ""Menu_File"": ""_Fichier"",
  ""Menu_File_OpenArchive"": ""_Ouvrir une archive..."",
  ""Menu_File_NewArchive"": ""_Nouvelle archive / Compresser..."",
  ""Menu_File_Exit"": ""_Quitter"",

  ""Menu_Edit"": ""_Édition"",
  ""Menu_Edit_SelectAll"": ""_Tout sélectionner"",
  ""Menu_Edit_InvertSelection"": ""_Inverser la sélection"",
  ""Menu_Edit_Copy"": ""_Copier"",
  ""Menu_Edit_Cut"": ""C_ouper"",
  ""Menu_Edit_Paste"": ""C_oller"",
  ""Menu_Edit_Delete"": ""_Supprimer"",

  ""Menu_View"": ""_Affichage"",
  ""Menu_View_FolderTree"": ""Afficher l'_arborescence des dossiers"",
  ""Menu_View_TwoPanels"": ""_Deux panneaux (Double volet)"",
  ""Menu_View_Toolbars"": ""_Barres d'outils"",
  ""Menu_View_Themes"": ""_Thèmes et couleurs"",
  ""Menu_View_SortBy"": ""_Trier les fichiers par"",
  ""Menu_View_Refresh"": ""_Actualiser"",

  ""Menu_Tools"": ""_Outils"",
  ""Menu_Tools_Plugins"": ""_Plugins et accélération matérielle..."",
  ""Menu_Tools_Benchmark"": ""_Benchmark matériel et télémétrie"",
  ""Menu_Tools_Entropy"": ""_Audit d'entropie de Shannon"",
  ""Menu_Tools_Test"": ""_Tester l'intégrité de l'archive"",
  ""Menu_Tools_Options"": ""_Options et préférences..."",

  ""Menu_Help"": ""_Aide"",
  ""Menu_Help_Guide"": ""_Centre de connaissances sur la compression..."",
  ""Menu_Help_Contents"": ""_Sommaire / Référence rapide"",
  ""Menu_Help_About"": ""_À propos d'URU..."",

  ""Toolbar_Add"": ""Ajouter"",
  ""Toolbar_Extract"": ""Extraire"",
  ""Toolbar_Test"": ""Tester"",
  ""Toolbar_View"": ""Afficher"",
  ""Toolbar_Delete"": ""Supprimer"",
  ""Toolbar_Benchmark"": ""Benchmark"",
  ""Toolbar_Entropy"": ""Entropie"",
  ""Toolbar_Info"": ""Propriétés"",
  ""Toolbar_Settings"": ""Options"",

  ""Header_Name"": ""Nom"",
  ""Header_Size"": ""Taille"",
  ""Header_PackedSize"": ""Taille compressée"",
  ""Header_Ratio"": ""Ratio"",
  ""Header_Modified"": ""Modifié le"",
  ""Header_Method"": ""Méthode"",
  ""Header_Attributes"": ""Attributs"",
  ""Header_CrcHash"": ""CRC / Hachage"",

  ""Settings_Title"": ""Options et préférences"",
  ""Settings_Tab_General"": ""Général"",
  ""Settings_Tab_Integration"": ""Intégration"",
  ""Settings_Tab_Folders"": ""Dossiers"",
  ""Settings_Tab_Editor"": ""Éditeur"",
  ""Settings_Tab_Settings"": ""Paramètres"",
  ""Settings_Tab_Security"": ""Sécurité"",
  ""Settings_Tab_Plugins"": ""Plugins"",
  ""Settings_Tab_Language"": ""Langue"",
  ""Settings_Language_Prompt"": ""Choisir la langue de l'interface :"",

  ""Btn_OK"": ""OK"",
  ""Btn_Cancel"": ""Annuler"",
  ""Btn_Apply"": ""Appliquer"",
  ""Btn_Close"": ""Fermer""
}";

        public static string GetJapanese() =>
@"{
  ""_LanguageCode"": ""ja-JP"",
  ""_LanguageDisplayName"": ""Japanese (日本語)"",
  ""_LanguageNativeName"": ""日本語"",

  ""App_Title"": ""URU アーカイブスイート"",
  ""Menu_File"": ""ファイル(_F)"",
  ""Menu_File_OpenArchive"": ""アーカイブを開く(_O)..."",
  ""Menu_File_NewArchive"": ""新規アーカイブ作成 / 圧縮(_N)..."",
  ""Menu_File_Exit"": ""終了(_X)"",

  ""Menu_Edit"": ""編集(_E)"",
  ""Menu_Edit_SelectAll"": ""すべて選択(_A)"",
  ""Menu_Edit_InvertSelection"": ""選択を反転(_I)"",
  ""Menu_Edit_Copy"": ""コピー(_C)"",
  ""Menu_Edit_Cut"": ""切り取り(_T)"",
  ""Menu_Edit_Paste"": ""貼り付け(_P)"",
  ""Menu_Edit_Delete"": ""削除(_D)"",

  ""Menu_View"": ""表示(_V)"",
  ""Menu_View_FolderTree"": ""フォルダーツリーを表示(_F)"",
  ""Menu_View_TwoPanels"": ""2画面分割ビュー(_T)"",
  ""Menu_View_Toolbars"": ""ツールバー(_B)"",
  ""Menu_View_Themes"": ""テーマとアクセントカラー(_H)"",
  ""Menu_View_SortBy"": ""並べ替え(_S)"",
  ""Menu_View_Refresh"": ""最新の情報に更新(_R)"",

  ""Menu_Tools"": ""ツール(_T)"",
  ""Menu_Tools_Plugins"": ""プラグインとハードウェアアクセラレーション(_P)..."",
  ""Menu_Tools_Benchmark"": ""ハードウェアベンチマークと測定(_B)"",
  ""Menu_Tools_Entropy"": ""シャノンエントロピー監査(_E)"",
  ""Menu_Tools_Test"": ""アーカイブ整合性テスト(_T)"",
  ""Menu_Tools_Options"": ""オプションと設定(_O)..."",

  ""Menu_Help"": ""ヘルプ(_H)"",
  ""Menu_Help_Guide"": ""圧縮とフォーマットナレッジセンター(_G)..."",
  ""Menu_Help_Contents"": ""目次 / クイックリファレンス(_C)"",
  ""Menu_Help_About"": ""URU について(_A)..."",

  ""Toolbar_Add"": ""追加"",
  ""Toolbar_Extract"": ""展開"",
  ""Toolbar_Test"": ""テスト"",
  ""Toolbar_View"": ""表示"",
  ""Toolbar_Delete"": ""削除"",
  ""Toolbar_Benchmark"": ""測定"",
  ""Toolbar_Entropy"": ""エントロピー"",
  ""Toolbar_Info"": ""情報"",
  ""Toolbar_Settings"": ""設定"",

  ""Header_Name"": ""名前"",
  ""Header_Size"": ""サイズ"",
  ""Header_PackedSize"": ""圧縮サイズ"",
  ""Header_Ratio"": ""圧縮率"",
  ""Header_Modified"": ""更新日時"",
  ""Header_Method"": ""圧縮方式"",
  ""Header_Attributes"": ""属性"",
  ""Header_CrcHash"": ""CRC / ハッシュ"",

  ""Settings_Title"": ""オプションと環境設定"",
  ""Settings_Tab_General"": ""全般"",
  ""Settings_Tab_Integration"": ""関連付け"",
  ""Settings_Tab_Folders"": ""フォルダー"",
  ""Settings_Tab_Editor"": ""エディター"",
  ""Settings_Tab_Settings"": ""設定"",
  ""Settings_Tab_Security"": ""セキュリティ"",
  ""Settings_Tab_Plugins"": ""プラグイン"",
  ""Settings_Tab_Language"": ""言語"",
  ""Settings_Language_Prompt"": ""インターフェイス言語を選択:"",

  ""Btn_OK"": ""OK"",
  ""Btn_Cancel"": ""キャンセル"",
  ""Btn_Apply"": ""適用"",
  ""Btn_Close"": ""閉じる""
}";

        public static string GetChinese() =>
@"{
  ""_LanguageCode"": ""zh-CN"",
  ""_LanguageDisplayName"": ""Chinese (简体中文)"",
  ""_LanguageNativeName"": ""简体中文"",

  ""App_Title"": ""URU 归档压缩套件"",
  ""Menu_File"": ""文件(_F)"",
  ""Menu_File_OpenArchive"": ""打开压缩文件(_O)..."",
  ""Menu_File_NewArchive"": ""新建压缩文件(_N)..."",
  ""Menu_File_Exit"": ""退出(_X)"",

  ""Menu_Edit"": ""编辑(_E)"",
  ""Menu_Edit_SelectAll"": ""全选(_A)"",
  ""Menu_Edit_InvertSelection"": ""反向选择(_I)"",
  ""Menu_Edit_Copy"": ""复制(_C)"",
  ""Menu_Edit_Cut"": ""剪切(_T)"",
  ""Menu_Edit_Paste"": ""粘贴(_P)"",
  ""Menu_Edit_Delete"": ""删除(_D)"",

  ""Menu_View"": ""查看(_V)"",
  ""Menu_View_FolderTree"": ""显示文件夹树(_F)"",
  ""Menu_View_TwoPanels"": ""双窗口视图(_T)"",
  ""Menu_View_Toolbars"": ""工具栏(_B)"",
  ""Menu_View_Themes"": ""主题与强调色(_H)"",
  ""Menu_View_SortBy"": ""排序方式(_S)"",
  ""Menu_View_Refresh"": ""刷新(_R)"",

  ""Menu_Tools"": ""工具(_T)"",
  ""Menu_Tools_Plugins"": ""插件与硬件加速扩展(_P)..."",
  ""Menu_Tools_Benchmark"": ""硬件性能基准测试(_B)"",
  ""Menu_Tools_Entropy"": ""香农熵安全审计(_E)"",
  ""Menu_Tools_Test"": ""测试文件完整性(_T)"",
  ""Menu_Tools_Options"": ""选项与首选项(_O)..."",

  ""Menu_Help"": ""帮助(_H)"",
  ""Menu_Help_Guide"": ""压缩算法与格式知识库(_G)..."",
  ""Menu_Help_Contents"": ""目录与快速参考(_C)"",
  ""Menu_Help_About"": ""关于 URU(_A)..."",

  ""Toolbar_Add"": ""添加"",
  ""Toolbar_Extract"": ""解压"",
  ""Toolbar_Test"": ""测试"",
  ""Toolbar_View"": ""查看"",
  ""Toolbar_Delete"": ""删除"",
  ""Toolbar_Benchmark"": ""基准"",
  ""Toolbar_Entropy"": ""熵值"",
  ""Toolbar_Info"": ""信息"",
  ""Toolbar_Settings"": ""设置"",

  ""Header_Name"": ""名称"",
  ""Header_Size"": ""大小"",
  ""Header_PackedSize"": ""压缩后大小"",
  ""Header_Ratio"": ""压缩率"",
  ""Header_Modified"": ""修改时间"",
  ""Header_Method"": ""压缩算法"",
  ""Header_Attributes"": ""属性"",
  ""Header_CrcHash"": ""CRC / 校验码"",

  ""Settings_Title"": ""选项与首选项"",
  ""Settings_Tab_General"": ""常规"",
  ""Settings_Tab_Integration"": ""系统关联"",
  ""Settings_Tab_Folders"": ""目录"",
  ""Settings_Tab_Editor"": ""编辑器"",
  ""Settings_Tab_Settings"": ""系统设置"",
  ""Settings_Tab_Security"": ""安全"",
  ""Settings_Tab_Plugins"": ""插件"",
  ""Settings_Tab_Language"": ""语言 (Language)"",
  ""Settings_Language_Prompt"": ""选择界面语言:"",

  ""Btn_OK"": ""确定"",
  ""Btn_Cancel"": ""取消"",
  ""Btn_Apply"": ""应用"",
  ""Btn_Close"": ""关闭""
}";
    }
}
