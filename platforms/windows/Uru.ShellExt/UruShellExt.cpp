/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * Contact: https://github.com/saleesh4u
 *
 * URU Windows Shell Extension Implementation
 * Provides dual-mode integration:
 * 1. Classic Windows Context Menu (IShellExtInit + IContextMenu3) for Win10/Win11 "Show more options"
 * 2. Modern Windows 11 Context Menu (IExplorerCommand) for top-level Win11 Explorer
 */

#include "UruShellExt.h"
#include <algorithm>
#include <new>

HINSTANCE g_hInst = nullptr;
long g_serverLocks = 0;

static std::wstring GetExecutableDirectory() {
    wchar_t path[MAX_PATH] = { 0 };
    if (GetModuleFileNameW(g_hInst, path, MAX_PATH)) {
        wchar_t* lastSlash = wcsrchr(path, L'\\');
        if (lastSlash) {
            *lastSlash = L'\0';
            return std::wstring(path);
        }
    }
    return L"C:\\URU";
}

static std::wstring ToLower(const std::wstring& str) {
    std::wstring out = str;
    std::transform(out.begin(), out.end(), out.begin(), ::towlower);
    return out;
}

static HBITMAP CreateMenuBitmapFromIcon(HICON hIcon) {
    if (!hIcon) return nullptr;

    HDC hdcScreen = GetDC(nullptr);
    if (!hdcScreen) return nullptr;

    HDC hdcMem = CreateCompatibleDC(hdcScreen);
    if (!hdcMem) {
        ReleaseDC(nullptr, hdcScreen);
        return nullptr;
    }

    BITMAPINFO bmi = { 0 };
    bmi.bmiHeader.biSize = sizeof(BITMAPINFOHEADER);
    bmi.bmiHeader.biWidth = 16;
    bmi.bmiHeader.biHeight = 16;
    bmi.bmiHeader.biPlanes = 1;
    bmi.bmiHeader.biBitCount = 32;
    bmi.bmiHeader.biCompression = BI_RGB;

    void* pBits = nullptr;
    HBITMAP hBitmap = CreateDIBSection(hdcMem, &bmi, DIB_RGB_COLORS, &pBits, nullptr, 0);
    if (hBitmap && pBits) {
        HBITMAP hOldBmp = (HBITMAP)SelectObject(hdcMem, hBitmap);
        memset(pBits, 0, 16 * 16 * 4);
        DrawIconEx(hdcMem, 0, 0, hIcon, 16, 16, 0, nullptr, DI_NORMAL);
        SelectObject(hdcMem, hOldBmp);
    }

    DeleteDC(hdcMem);
    ReleaseDC(nullptr, hdcScreen);
    return hBitmap;
}

// ============================================================================
// CUruShellExt Implementation
// ============================================================================

CUruShellExt::CUruShellExt(UruCommandType cmdType, const std::wstring& targetPath, const std::vector<std::wstring>& targetPaths)
    : m_refCount(1), m_cmdType(cmdType), m_targetPath(targetPath), m_targetPaths(targetPaths), m_isArchive(false), m_hMenuBmp(nullptr) {
    InterlockedIncrement(&g_serverLocks);
    InitIconBitmap();
    if (!m_targetPath.empty() || !m_targetPaths.empty()) {
        if (m_targetPaths.size() > 1) {
            bool allArchives = true;
            for (const auto& p : m_targetPaths) {
                if (!IsArchiveFile(p)) {
                    allArchives = false;
                    break;
                }
            }
            m_isArchive = allArchives;
        } else if (!m_targetPath.empty()) {
            m_isArchive = IsArchiveFile(m_targetPath);
        }
    }
}

CUruShellExt::~CUruShellExt() {
    if (m_hMenuBmp) {
        DeleteObject(m_hMenuBmp);
        m_hMenuBmp = nullptr;
    }
    InterlockedDecrement(&g_serverLocks);
}

void CUruShellExt::InitIconBitmap() {
    if (m_hMenuBmp) return;

    HICON hIcon = (HICON)LoadImageW(g_hInst, MAKEINTRESOURCEW(101), IMAGE_ICON, 16, 16, LR_DEFAULTCOLOR);
    if (!hIcon) {
        std::wstring iconPath = GetExecutableDirectory() + L"\\uru.ico";
        hIcon = (HICON)LoadImageW(nullptr, iconPath.c_str(), IMAGE_ICON, 16, 16, LR_LOADFROMFILE);
    }
    if (hIcon) {
        m_hMenuBmp = CreateMenuBitmapFromIcon(hIcon);
        DestroyIcon(hIcon);
    }
}

IFACEMETHODIMP CUruShellExt::QueryInterface(REFIID riid, void** ppv) {
    if (!ppv) return E_POINTER;
    *ppv = nullptr;

    if (IsEqualIID(riid, IID_IUnknown)) {
        *ppv = static_cast<IShellExtInit*>(this);
    } else if (IsEqualIID(riid, IID_IShellExtInit)) {
        *ppv = static_cast<IShellExtInit*>(this);
    } else if (IsEqualIID(riid, IID_IContextMenu)) {
        *ppv = static_cast<IContextMenu*>(static_cast<IContextMenu3*>(this));
    } else if (IsEqualIID(riid, IID_IContextMenu2)) {
        *ppv = static_cast<IContextMenu2*>(static_cast<IContextMenu3*>(this));
    } else if (IsEqualIID(riid, IID_IContextMenu3)) {
        *ppv = static_cast<IContextMenu3*>(this);
    } else if (IsEqualIID(riid, IID_IExplorerCommand)) {
        *ppv = static_cast<IExplorerCommand*>(this);
    } else {
        return E_NOINTERFACE;
    }

    AddRef();
    return S_OK;
}

IFACEMETHODIMP_(ULONG) CUruShellExt::AddRef() {
    return InterlockedIncrement(&m_refCount);
}

IFACEMETHODIMP_(ULONG) CUruShellExt::Release() {
    long count = InterlockedDecrement(&m_refCount);
    if (count == 0) {
        delete this;
    }
    return count;
}

static bool EndsWith(const std::wstring& str, const std::wstring& suffix) {
    if (str.length() < suffix.length()) return false;
    return str.compare(str.length() - suffix.length(), suffix.length(), suffix) == 0;
}

bool CUruShellExt::IsArchiveFile(const std::wstring& path) {
    DWORD attr = GetFileAttributesW(path.c_str());
    if (attr != INVALID_FILE_ATTRIBUTES && (attr & FILE_ATTRIBUTE_DIRECTORY)) {
        return false;
    }
    std::wstring lower = ToLower(path);
    return (EndsWith(lower, L".zur") ||
            EndsWith(lower, L".zip") ||
            EndsWith(lower, L".tar") ||
            EndsWith(lower, L".tar.gz") ||
            EndsWith(lower, L".tgz") ||
            EndsWith(lower, L".tar.zst") ||
            EndsWith(lower, L".tzst") ||
            EndsWith(lower, L".7z") ||
            EndsWith(lower, L".rar") ||
            EndsWith(lower, L".zst") ||
            EndsWith(lower, L".gz") ||
            EndsWith(lower, L".xz") ||
            EndsWith(lower, L".bz2") ||
            EndsWith(lower, L".iso") ||
            EndsWith(lower, L".cab") ||
            EndsWith(lower, L".wim"));
}

std::wstring CUruShellExt::GetArchiveBaseName(const std::wstring& path) {
    size_t lastSlash = path.find_last_of(L"\\/");
    std::wstring name = (lastSlash == std::wstring::npos) ? path : path.substr(lastSlash + 1);
    size_t dot = name.find_last_of(L'.');
    if (dot != std::wstring::npos && dot > 0) {
        return name.substr(0, dot);
    }
    return name;
}

std::vector<std::wstring> CUruShellExt::GetPathsFromItemArray(IShellItemArray* psiItemArray) {
    std::vector<std::wstring> paths;
    if (psiItemArray) {
        DWORD count = 0;
        if (SUCCEEDED(psiItemArray->GetCount(&count))) {
            for (DWORD i = 0; i < count; ++i) {
                IShellItem* item = nullptr;
                if (SUCCEEDED(psiItemArray->GetItemAt(i, &item)) && item) {
                    LPWSTR pszPath = nullptr;
                    if (SUCCEEDED(item->GetDisplayName(SIGDN_FILESYSPATH, &pszPath)) && pszPath) {
                        paths.push_back(pszPath);
                        CoTaskMemFree(pszPath);
                    }
                    item->Release();
                }
            }
        }
    }

    if (paths.empty() && !m_targetPaths.empty()) {
        return m_targetPaths;
    }
    if (paths.empty() && !m_targetPath.empty()) {
        paths.push_back(m_targetPath);
    }
    return paths;
}

void CUruShellExt::LaunchProcess(const std::wstring& appPath, const std::wstring& arguments, const std::wstring& workDir, bool silent) {
    STARTUPINFOW si = { sizeof(si) };
    PROCESS_INFORMATION pi = { 0 };

    DWORD dwFlags = 0;
    if (silent) {
        dwFlags = CREATE_NO_WINDOW;
        si.dwFlags |= STARTF_USESHOWWINDOW;
        si.wShowWindow = SW_HIDE;
    }

    std::wstring cmdLine = L"\"" + appPath + L"\" " + arguments;
    std::vector<wchar_t> cmdBuffer(cmdLine.begin(), cmdLine.end());
    cmdBuffer.push_back(L'\0');

    BOOL success = CreateProcessW(
        nullptr,
        cmdBuffer.data(),
        nullptr,
        nullptr,
        FALSE,
        dwFlags,
        nullptr,
        workDir.empty() ? nullptr : workDir.c_str(),
        &si,
        &pi
    );

    if (success) {
        CloseHandle(pi.hProcess);
        CloseHandle(pi.hThread);
    }
}

// ============================================================================
// IShellExtInit Implementation (Classic Windows Explorer)
// ============================================================================

IFACEMETHODIMP CUruShellExt::Initialize(PCIDLIST_ABSOLUTE pidlFolder, IDataObject* pdtobj, HKEY hkeyProgID) {
    m_targetPaths.clear();
    m_targetPath.clear();
    m_isArchive = false;

    if (pdtobj) {
        FORMATETC fmt = { CF_HDROP, nullptr, DVASPECT_CONTENT, -1, TYMED_HGLOBAL };
        STGMEDIUM stg = { TYMED_HGLOBAL };
        if (SUCCEEDED(pdtobj->GetData(&fmt, &stg))) {
            HDROP hDrop = (HDROP)GlobalLock(stg.hGlobal);
            if (hDrop) {
                UINT count = DragQueryFileW(hDrop, 0xFFFFFFFF, nullptr, 0);
                for (UINT i = 0; i < count; ++i) {
                    wchar_t szPath[MAX_PATH] = { 0 };
                    if (DragQueryFileW(hDrop, i, szPath, MAX_PATH)) {
                        m_targetPaths.push_back(szPath);
                    }
                }
                GlobalUnlock(stg.hGlobal);
            }
            ReleaseStgMedium(&stg);
        }
    } else if (pidlFolder) {
        wchar_t szFolder[MAX_PATH] = { 0 };
        if (SHGetPathFromIDListW(pidlFolder, szFolder)) {
            m_targetPaths.push_back(szFolder);
        }
    }

    if (!m_targetPaths.empty()) {
        m_targetPath = m_targetPaths[0];

        bool allArchives = true;
        for (const auto& p : m_targetPaths) {
            if (!IsArchiveFile(p)) {
                allArchives = false;
                break;
            }
        }
        m_isArchive = allArchives;
    }

    return S_OK;
}

// ============================================================================
// IContextMenu & IContextMenu3 Implementation (Classic Windows Explorer)
// ============================================================================

enum ArchiveCmdId {
    CMD_OPEN = 0,
    CMD_EXTRACT_DIALOG = 1,
    CMD_EXTRACT_HERE = 2,
    CMD_EXTRACT_FOLDER = 3,
    CMD_TEST = 4,
    CMD_ARCHIVE_COUNT = 5
};

enum NonArchiveCmdId {
    CMD_ADD_DIALOG = 0,
    CMD_ADD_ZUR = 1,
    CMD_ADD_ZIP = 2,
    CMD_NON_ARCHIVE_COUNT = 3
};

enum class UruStringId {
    OpenWithUru,
    ExtractFiles,
    ExtractHere,
    ExtractFolderPrefix,
    TestIntegrity,
    AddArchive,
    AddZurPrefix,
    AddZipPrefix,
    ToolTip
};

static std::wstring GetLocalizedString(UruStringId id, const std::wstring& param = L"") {
    LANGID langId = PRIMARYLANGID(GetUserDefaultUILanguage());
    switch (langId) {
        case LANG_GERMAN: // 0x07
            switch (id) {
                case UruStringId::OpenWithUru: return L"Mit URU \u00f6ffnen";
                case UruStringId::ExtractFiles: return L"Dateien entpacken...";
                case UruStringId::ExtractHere: return L"Hier entpacken";
                case UruStringId::ExtractFolderPrefix: return L"Entpacken nach \"" + param + L"\\\"";
                case UruStringId::TestIntegrity: return L"Archivintegrit\u00e4t testen";
                case UruStringId::AddArchive: return L"Zu Archiv hinzuf\u00fcgen...";
                case UruStringId::AddZurPrefix: return L"Zu \"" + param + L".zur\" hinzuf\u00fcgen";
                case UruStringId::AddZipPrefix: return L"Zu \"" + param + L".zip\" hinzuf\u00fcgen";
                case UruStringId::ToolTip: return L"Universal aRchiving Utility";
            }
            break;

        case LANG_SPANISH: // 0x0a
            switch (id) {
                case UruStringId::OpenWithUru: return L"Abrir con URU";
                case UruStringId::ExtractFiles: return L"Extraer archivos...";
                case UruStringId::ExtractHere: return L"Extraer aqu\u00ed";
                case UruStringId::ExtractFolderPrefix: return L"Extraer en \"" + param + L"\\\"";
                case UruStringId::TestIntegrity: return L"Comprobar integridad del archivo";
                case UruStringId::AddArchive: return L"A\u00f1adir al archivo...";
                case UruStringId::AddZurPrefix: return L"A\u00f1adir a \"" + param + L".zur\"";
                case UruStringId::AddZipPrefix: return L"A\u00f1adir a \"" + param + L".zip\"";
                case UruStringId::ToolTip: return L"Universal aRchiving Utility";
            }
            break;

        case LANG_FRENCH: // 0x0c
            switch (id) {
                case UruStringId::OpenWithUru: return L"Ouvrir avec URU";
                case UruStringId::ExtractFiles: return L"Extraire les fichiers...";
                case UruStringId::ExtractHere: return L"Extraire ici";
                case UruStringId::ExtractFolderPrefix: return L"Extraire vers \"" + param + L"\\\"";
                case UruStringId::TestIntegrity: return L"Tester l'int\u00e9grit\u00e9 de l'archive";
                case UruStringId::AddArchive: return L"Ajouter \u00e0 l'archive...";
                case UruStringId::AddZurPrefix: return L"Ajouter \u00e0 \"" + param + L".zur\"";
                case UruStringId::AddZipPrefix: return L"Ajouter \u00e0 \"" + param + L".zip\"";
                case UruStringId::ToolTip: return L"Universal aRchiving Utility";
            }
            break;

        case LANG_JAPANESE: // 0x11
            switch (id) {
                case UruStringId::OpenWithUru: return L"URU \u3067\u958b\u304f";
                case UruStringId::ExtractFiles: return L"\u30d5\u30a1\u30a4\u30eb\u3092\u5c55\u958b...";
                case UruStringId::ExtractHere: return L"\u3053\u3053\u306b\u5c55\u958b";
                case UruStringId::ExtractFolderPrefix: return L"\"" + param + L"\\\" \u306b\u5c55\u958b";
                case UruStringId::TestIntegrity: return L"\u30a2\u30fc\u30ab\u30a4\u30d6\u306e\u6574\u5408\u6027\u3092\u30c6\u30b9\u30c8";
                case UruStringId::AddArchive: return L"\u30a2\u30fc\u30ab\u30a4\u30d6\u306b\u8ffd\u52a0...";
                case UruStringId::AddZurPrefix: return L"\"" + param + L".zur\" \u306b\u8ffd\u52a0";
                case UruStringId::AddZipPrefix: return L"\"" + param + L".zip\" \u306b\u8ffd\u52a0";
                case UruStringId::ToolTip: return L"Universal aRchiving Utility";
            }
            break;

        case LANG_CHINESE: // 0x04
            switch (id) {
                case UruStringId::OpenWithUru: return L"\u7528 URU \u6253\u5f00";
                case UruStringId::ExtractFiles: return L"\u89e3\u538b\u6587\u4ef6...";
                case UruStringId::ExtractHere: return L"\u89e3\u538b\u5230\u5f53\u524d\u6587\u4ef6\u5939";
                case UruStringId::ExtractFolderPrefix: return L"\u89e3\u538b\u5230 \"" + param + L"\\\"";
                case UruStringId::TestIntegrity: return L"\u6d4b\u8bd5\u538b\u7f29\u5305\u5b8c\u6574\u6027";
                case UruStringId::AddArchive: return L"\u6dfb\u52a0\u5230\u538b\u7f29\u5305...";
                case UruStringId::AddZurPrefix: return L"\u6dfb\u52a0\u5230 \"" + param + L".zur\"";
                case UruStringId::AddZipPrefix: return L"\u6dfb\u52a0\u5230 \"" + param + L".zip\"";
                case UruStringId::ToolTip: return L"Universal aRchiving Utility";
            }
            break;

        default: // English and others
            switch (id) {
                case UruStringId::OpenWithUru: return L"Open with URU";
                case UruStringId::ExtractFiles: return L"Extract files...";
                case UruStringId::ExtractHere: return L"Extract Here";
                case UruStringId::ExtractFolderPrefix: return L"Extract to \"" + param + L"\\\"";
                case UruStringId::TestIntegrity: return L"Test archive integrity";
                case UruStringId::AddArchive: return L"Add to archive...";
                case UruStringId::AddZurPrefix: return L"Add to \"" + param + L".zur\"";
                case UruStringId::AddZipPrefix: return L"Add to \"" + param + L".zip\"";
                case UruStringId::ToolTip: return L"Universal aRchiving Utility";
            }
            break;
    }
    return L"";
}

static void AddContextMenuItem(HMENU hMenu, UINT pos, UINT idCmd, const std::wstring& text, HBITMAP hBmp) {
    MENUITEMINFOW mii = { sizeof(mii) };
    mii.fMask = MIIM_STRING | MIIM_ID;
    mii.wID = idCmd;
    mii.dwTypeData = const_cast<LPWSTR>(text.c_str());
    if (hBmp) {
        mii.fMask |= MIIM_BITMAP;
        mii.hbmpItem = hBmp;
    }
    InsertMenuItemW(hMenu, pos, TRUE, &mii);
}

IFACEMETHODIMP CUruShellExt::QueryContextMenu(HMENU hmenu, UINT indexMenu, UINT idCmdFirst, UINT idCmdLast, UINT uFlags) {
    if (uFlags & CMF_DEFAULTONLY) {
        return MAKE_HRESULT(SEVERITY_SUCCESS, 0, 0);
    }
    if (m_targetPaths.empty() && m_targetPath.empty()) {
        return MAKE_HRESULT(SEVERITY_SUCCESS, 0, 0);
    }

    HMENU hSubMenu = CreatePopupMenu();
    if (!hSubMenu) {
        return E_FAIL;
    }

    std::wstring baseName = GetArchiveBaseName(m_targetPath);
    UINT numCommands = 0;

    if (m_isArchive) {
        // 1. ARCHIVE FILES: ONLY EXTRACTION & INTEGRITY ACTIONS
        AddContextMenuItem(hSubMenu, 0, idCmdFirst + CMD_OPEN, GetLocalizedString(UruStringId::OpenWithUru), m_hMenuBmp);
        AddContextMenuItem(hSubMenu, 1, idCmdFirst + CMD_EXTRACT_DIALOG, GetLocalizedString(UruStringId::ExtractFiles), m_hMenuBmp);
        AddContextMenuItem(hSubMenu, 2, idCmdFirst + CMD_EXTRACT_HERE, GetLocalizedString(UruStringId::ExtractHere), m_hMenuBmp);
        AddContextMenuItem(hSubMenu, 3, idCmdFirst + CMD_EXTRACT_FOLDER, GetLocalizedString(UruStringId::ExtractFolderPrefix, baseName), m_hMenuBmp);
        AddContextMenuItem(hSubMenu, 4, idCmdFirst + CMD_TEST, GetLocalizedString(UruStringId::TestIntegrity), m_hMenuBmp);
        numCommands = CMD_ARCHIVE_COUNT;
    } else {
        // 2. FOLDERS & REGULAR FILES: ONLY COMPRESSION ACTIONS
        AddContextMenuItem(hSubMenu, 0, idCmdFirst + CMD_ADD_DIALOG, GetLocalizedString(UruStringId::AddArchive), m_hMenuBmp);
        AddContextMenuItem(hSubMenu, 1, idCmdFirst + CMD_ADD_ZUR, GetLocalizedString(UruStringId::AddZurPrefix, baseName), m_hMenuBmp);
        AddContextMenuItem(hSubMenu, 2, idCmdFirst + CMD_ADD_ZIP, GetLocalizedString(UruStringId::AddZipPrefix, baseName), m_hMenuBmp);
        numCommands = CMD_NON_ARCHIVE_COUNT;
    }

    // Insert root "URU" menu item into Explorer's hmenu
    MENUITEMINFOW mii = { sizeof(mii) };
    mii.fMask = MIIM_STRING | MIIM_SUBMENU;
    mii.dwTypeData = const_cast<LPWSTR>(L"URU");
    mii.hSubMenu = hSubMenu;

    if (m_hMenuBmp) {
        mii.fMask |= MIIM_BITMAP;
        mii.hbmpItem = m_hMenuBmp;
    }

    if (!InsertMenuItemW(hmenu, indexMenu, TRUE, &mii)) {
        DestroyMenu(hSubMenu);
        return HRESULT_FROM_WIN32(GetLastError());
    }

    return MAKE_HRESULT(SEVERITY_SUCCESS, 0, numCommands);
}

IFACEMETHODIMP CUruShellExt::InvokeCommand(LPCMINVOKECOMMANDINFO pici) {
    if (!pici) return E_POINTER;
    if (HIWORD(pici->lpVerb) != 0) {
        return E_INVALIDARG;
    }

    UINT cmdId = LOWORD(pici->lpVerb);
    std::wstring exeDir = GetExecutableDirectory();
    std::wstring appExe = exeDir + L"\\UruApp.exe";
    std::wstring cliExe = exeDir + L"\\uru.exe";

    if (GetFileAttributesW(appExe.c_str()) == INVALID_FILE_ATTRIBUTES) {
        appExe = L"C:\\URU\\UruApp.exe";
    }
    if (GetFileAttributesW(cliExe.c_str()) == INVALID_FILE_ATTRIBUTES) {
        cliExe = L"C:\\URU\\uru.exe";
    }

    std::wstring firstPath = m_targetPath;
    std::wstring parentDir;
    size_t slash = firstPath.find_last_of(L"\\/");
    if (slash != std::wstring::npos) {
        parentDir = firstPath.substr(0, slash);
    }
    std::wstring baseName = GetArchiveBaseName(firstPath);

    if (m_isArchive) {
        switch (cmdId) {
            case CMD_OPEN: {
                std::wstring args = L"\"" + firstPath + L"\"";
                LaunchProcess(appExe, args, parentDir, false);
                break;
            }
            case CMD_EXTRACT_DIALOG: {
                std::wstring args = L"--extract \"" + firstPath + L"\"";
                LaunchProcess(appExe, args, parentDir, false);
                break;
            }
            case CMD_EXTRACT_HERE: {
                std::wstring args = L"--progress-extract \"" + firstPath + L"\" \".\"";
                LaunchProcess(appExe, args, parentDir, false);
                break;
            }
            case CMD_EXTRACT_FOLDER: {
                std::wstring destDir = parentDir + L"\\" + baseName;
                std::wstring args = L"--progress-extract \"" + firstPath + L"\" \"" + destDir + L"\"";
                LaunchProcess(appExe, args, parentDir, false);
                break;
            }
            case CMD_TEST: {
                std::wstring args = L"--progress-test \"" + firstPath + L"\"";
                LaunchProcess(appExe, args, parentDir, false);
                break;
            }
            default:
                return E_INVALIDARG;
        }
    } else {
        switch (cmdId) {
            case CMD_ADD_DIALOG: {
                std::wstring args = L"--add";
                for (const auto& p : m_targetPaths) {
                    args += L" \"" + p + L"\"";
                }
                LaunchProcess(appExe, args, parentDir, false);
                break;
            }
            case CMD_ADD_ZUR: {
                std::wstring targetArc = parentDir + L"\\" + baseName + L".zur";
                std::wstring args = L"--progress-add \"" + targetArc + L"\"";
                for (const auto& p : m_targetPaths) {
                    args += L" \"" + p + L"\"";
                }
                LaunchProcess(appExe, args, parentDir, false);
                break;
            }
            case CMD_ADD_ZIP: {
                std::wstring targetArc = parentDir + L"\\" + baseName + L".zip";
                std::wstring args = L"--progress-add \"" + targetArc + L"\"";
                for (const auto& p : m_targetPaths) {
                    args += L" \"" + p + L"\"";
                }
                LaunchProcess(appExe, args, parentDir, false);
                break;
            }
            default:
                return E_INVALIDARG;
        }
    }

    return S_OK;
}

IFACEMETHODIMP CUruShellExt::GetCommandString(UINT_PTR idCmd, UINT uType, UINT* pReserved, LPSTR pszName, UINT cchMax) {
    return E_NOTIMPL;
}

IFACEMETHODIMP CUruShellExt::HandleMenuMsg(UINT uMsg, WPARAM wParam, LPARAM lParam) {
    return S_OK;
}

IFACEMETHODIMP CUruShellExt::HandleMenuMsg2(UINT uMsg, WPARAM wParam, LPARAM lParam, LRESULT* plResult) {
    if (plResult) *plResult = 0;
    return S_OK;
}

// ============================================================================
// IExplorerCommand Implementation (Modern Windows 11 Context Menu)
// ============================================================================

IFACEMETHODIMP CUruShellExt::GetTitle(IShellItemArray* psiItemArray, LPWSTR* ppszName) {
    if (!ppszName) return E_POINTER;
    *ppszName = nullptr;

    std::vector<std::wstring> paths = GetPathsFromItemArray(psiItemArray);
    if (!paths.empty()) {
        m_targetPath = paths[0];
        m_targetPaths = paths;
    }

    std::wstring baseName = L"Archive";
    if (!m_targetPath.empty()) {
        baseName = GetArchiveBaseName(m_targetPath);
    }

    std::wstring title;
    switch (m_cmdType) {
        case UruCommandType::Root:
            title = L"URU";
            break;
        case UruCommandType::AddDialog:
            title = GetLocalizedString(UruStringId::AddArchive);
            break;
        case UruCommandType::AddZur:
            title = GetLocalizedString(UruStringId::AddZurPrefix, baseName);
            break;
        case UruCommandType::AddZip:
            title = GetLocalizedString(UruStringId::AddZipPrefix, baseName);
            break;
        case UruCommandType::OpenArchive:
            title = GetLocalizedString(UruStringId::OpenWithUru);
            break;
        case UruCommandType::ExtractDialog:
            title = GetLocalizedString(UruStringId::ExtractFiles);
            break;
        case UruCommandType::ExtractHere:
            title = GetLocalizedString(UruStringId::ExtractHere);
            break;
        case UruCommandType::ExtractSubfolder:
            title = GetLocalizedString(UruStringId::ExtractFolderPrefix, baseName);
            break;
        case UruCommandType::TestArchive:
            title = GetLocalizedString(UruStringId::TestIntegrity);
            break;
    }

    return SHStrDupW(title.c_str(), ppszName);
}

IFACEMETHODIMP CUruShellExt::GetIcon(IShellItemArray* psiItemArray, LPWSTR* ppszIcon) {
    if (!ppszIcon) return E_POINTER;
    *ppszIcon = nullptr;

    wchar_t modulePath[MAX_PATH] = { 0 };
    if (GetModuleFileNameW(g_hInst, modulePath, MAX_PATH)) {
        std::wstring iconRes = std::wstring(modulePath) + L",-101";
        return SHStrDupW(iconRes.c_str(), ppszIcon);
    }

    std::wstring iconPath = GetExecutableDirectory() + L"\\uru.ico";
    return SHStrDupW(iconPath.c_str(), ppszIcon);
}

IFACEMETHODIMP CUruShellExt::GetToolTip(IShellItemArray* psiItemArray, LPWSTR* ppszToolTip) {
    if (!ppszToolTip) return E_POINTER;
    *ppszToolTip = nullptr;
    return SHStrDupW(GetLocalizedString(UruStringId::ToolTip).c_str(), ppszToolTip);
}

IFACEMETHODIMP CUruShellExt::GetCanonicalName(GUID* pguidCommandName) {
    if (!pguidCommandName) return E_POINTER;
    *pguidCommandName = CLSID_UruShellExt;
    return S_OK;
}

IFACEMETHODIMP CUruShellExt::GetState(IShellItemArray* psiItemArray, BOOL fOkToBeSlow, EXPCMDSTATE* pCmdState) {
    if (!pCmdState) return E_POINTER;
    *pCmdState = ECS_ENABLED;

    if (psiItemArray) {
        std::vector<std::wstring> paths = GetPathsFromItemArray(psiItemArray);
        if (!paths.empty()) {
            m_targetPath = paths[0];
            m_targetPaths = paths;
        }
    }

    return S_OK;
}

IFACEMETHODIMP CUruShellExt::GetFlags(EXPCMDFLAGS* pFlags) {
    if (!pFlags) return E_POINTER;
    if (m_cmdType == UruCommandType::Root) {
        *pFlags = ECF_HASSUBCOMMANDS;
    } else {
        *pFlags = ECF_DEFAULT;
    }
    return S_OK;
}

IFACEMETHODIMP CUruShellExt::EnumSubCommands(IEnumExplorerCommand** ppEnum) {
    if (!ppEnum) return E_POINTER;
    *ppEnum = nullptr;

    if (m_cmdType != UruCommandType::Root) {
        return E_NOTIMPL;
    }

    std::vector<CUruShellExt*> subCmds;
    bool isArchive = false;
    if (m_targetPaths.size() > 1) {
        bool allArchives = true;
        for (const auto& p : m_targetPaths) {
            if (!IsArchiveFile(p)) {
                allArchives = false;
                break;
            }
        }
        isArchive = allArchives;
    } else if (!m_targetPath.empty()) {
        isArchive = IsArchiveFile(m_targetPath);
    }

    if (isArchive) {
        // 1. ARCHIVE FILES: ONLY EXTRACTION & INTEGRITY ACTIONS
        subCmds.push_back(new CUruShellExt(UruCommandType::OpenArchive, m_targetPath, m_targetPaths));
        subCmds.push_back(new CUruShellExt(UruCommandType::ExtractDialog, m_targetPath, m_targetPaths));
        subCmds.push_back(new CUruShellExt(UruCommandType::ExtractHere, m_targetPath, m_targetPaths));
        subCmds.push_back(new CUruShellExt(UruCommandType::ExtractSubfolder, m_targetPath, m_targetPaths));
        subCmds.push_back(new CUruShellExt(UruCommandType::TestArchive, m_targetPath, m_targetPaths));
    } else {
        // 2. FOLDERS & REGULAR FILES: ONLY COMPRESSION ACTIONS
        subCmds.push_back(new CUruShellExt(UruCommandType::AddDialog, m_targetPath, m_targetPaths));
        subCmds.push_back(new CUruShellExt(UruCommandType::AddZur, m_targetPath, m_targetPaths));
        subCmds.push_back(new CUruShellExt(UruCommandType::AddZip, m_targetPath, m_targetPaths));
    }

    *ppEnum = new CUruEnumExplorerCommand(subCmds);
    return S_OK;
}

IFACEMETHODIMP CUruShellExt::Invoke(IShellItemArray* psiItemArray, IBindCtx* pbc) {
    std::vector<std::wstring> paths = GetPathsFromItemArray(psiItemArray);
    if (paths.empty()) return S_OK;

    std::wstring exeDir = GetExecutableDirectory();
    std::wstring appExe = exeDir + L"\\UruApp.exe";
    std::wstring cliExe = exeDir + L"\\uru.exe";

    if (GetFileAttributesW(appExe.c_str()) == INVALID_FILE_ATTRIBUTES) {
        appExe = L"C:\\URU\\UruApp.exe";
    }
    if (GetFileAttributesW(cliExe.c_str()) == INVALID_FILE_ATTRIBUTES) {
        cliExe = L"C:\\URU\\uru.exe";
    }

    std::wstring firstPath = paths[0];
    std::wstring parentDir;
    size_t slash = firstPath.find_last_of(L"\\/");
    if (slash != std::wstring::npos) {
        parentDir = firstPath.substr(0, slash);
    }
    std::wstring baseName = GetArchiveBaseName(firstPath);

    switch (m_cmdType) {
        case UruCommandType::AddDialog: {
            std::wstring args = L"--add";
            for (const auto& p : paths) {
                args += L" \"" + p + L"\"";
            }
            LaunchProcess(appExe, args, parentDir, false);
            break;
        }
        case UruCommandType::AddZur: {
            std::wstring targetArc = parentDir + L"\\" + baseName + L".zur";
            std::wstring args = L"--progress-add \"" + targetArc + L"\"";
            for (const auto& p : paths) {
                args += L" \"" + p + L"\"";
            }
            LaunchProcess(appExe, args, parentDir, false);
            break;
        }
        case UruCommandType::AddZip: {
            std::wstring targetArc = parentDir + L"\\" + baseName + L".zip";
            std::wstring args = L"--progress-add \"" + targetArc + L"\"";
            for (const auto& p : paths) {
                args += L" \"" + p + L"\"";
            }
            LaunchProcess(appExe, args, parentDir, false);
            break;
        }
        case UruCommandType::OpenArchive: {
            std::wstring args = L"\"" + firstPath + L"\"";
            LaunchProcess(appExe, args, parentDir, false);
            break;
        }
        case UruCommandType::ExtractDialog: {
            std::wstring args = L"--extract \"" + firstPath + L"\"";
            LaunchProcess(appExe, args, parentDir, false);
            break;
        }
        case UruCommandType::ExtractHere: {
            std::wstring args = L"--progress-extract \"" + firstPath + L"\" \".\"";
            LaunchProcess(appExe, args, parentDir, false);
            break;
        }
        case UruCommandType::ExtractSubfolder: {
            std::wstring destDir = parentDir + L"\\" + baseName;
            std::wstring args = L"--progress-extract \"" + firstPath + L"\" \"" + destDir + L"\"";
            LaunchProcess(appExe, args, parentDir, false);
            break;
        }
        case UruCommandType::TestArchive: {
            std::wstring args = L"--progress-test \"" + firstPath + L"\"";
            LaunchProcess(appExe, args, parentDir, false);
            break;
        }
        default:
            break;
    }

    return S_OK;
}

// ============================================================================
// CUruEnumExplorerCommand Implementation
// ============================================================================

CUruEnumExplorerCommand::CUruEnumExplorerCommand(const std::vector<CUruShellExt*>& commands)
    : m_refCount(1), m_index(0), m_commands(commands) {
    InterlockedIncrement(&g_serverLocks);
}

CUruEnumExplorerCommand::~CUruEnumExplorerCommand() {
    for (auto* cmd : m_commands) {
        if (cmd) cmd->Release();
    }
    m_commands.clear();
    InterlockedDecrement(&g_serverLocks);
}

IFACEMETHODIMP CUruEnumExplorerCommand::QueryInterface(REFIID riid, void** ppv) {
    static const QITAB qit[] = {
        QITABENT(CUruEnumExplorerCommand, IEnumExplorerCommand),
        { 0 }
    };
    return QISearch(this, qit, riid, ppv);
}

IFACEMETHODIMP_(ULONG) CUruEnumExplorerCommand::AddRef() {
    return InterlockedIncrement(&m_refCount);
}

IFACEMETHODIMP_(ULONG) CUruEnumExplorerCommand::Release() {
    long count = InterlockedDecrement(&m_refCount);
    if (count == 0) {
        delete this;
    }
    return count;
}

IFACEMETHODIMP CUruEnumExplorerCommand::Next(ULONG celt, IExplorerCommand** pUICommand, ULONG* pceltFetched) {
    if (!pUICommand) return E_POINTER;

    ULONG fetched = 0;
    while (m_index < m_commands.size() && fetched < celt) {
        pUICommand[fetched] = m_commands[m_index];
        pUICommand[fetched]->AddRef();
        m_index++;
        fetched++;
    }

    if (pceltFetched) {
        *pceltFetched = fetched;
    }

    return (fetched == celt) ? S_OK : S_FALSE;
}

IFACEMETHODIMP CUruEnumExplorerCommand::Skip(ULONG celt) {
    m_index += celt;
    if (m_index > m_commands.size()) {
        m_index = (ULONG)m_commands.size();
        return S_FALSE;
    }
    return S_OK;
}

IFACEMETHODIMP CUruEnumExplorerCommand::Reset() {
    m_index = 0;
    return S_OK;
}

IFACEMETHODIMP CUruEnumExplorerCommand::Clone(IEnumExplorerCommand** ppEnum) {
    if (!ppEnum) return E_POINTER;
    *ppEnum = nullptr;
    return E_NOTIMPL;
}

// ============================================================================
// CUruClassFactory Implementation
// ============================================================================

CUruClassFactory::CUruClassFactory() : m_refCount(1) {
    InterlockedIncrement(&g_serverLocks);
}

CUruClassFactory::~CUruClassFactory() {
    InterlockedDecrement(&g_serverLocks);
}

IFACEMETHODIMP CUruClassFactory::QueryInterface(REFIID riid, void** ppv) {
    static const QITAB qit[] = {
        QITABENT(CUruClassFactory, IClassFactory),
        { 0 }
    };
    return QISearch(this, qit, riid, ppv);
}

IFACEMETHODIMP_(ULONG) CUruClassFactory::AddRef() {
    return InterlockedIncrement(&m_refCount);
}

IFACEMETHODIMP_(ULONG) CUruClassFactory::Release() {
    long count = InterlockedDecrement(&m_refCount);
    if (count == 0) {
        delete this;
    }
    return count;
}

IFACEMETHODIMP CUruClassFactory::CreateInstance(IUnknown* pUnkOuter, REFIID riid, void** ppv) {
    if (!ppv) return E_POINTER;
    *ppv = nullptr;

    if (pUnkOuter) {
        return CLASS_E_NOAGGREGATION;
    }

    CUruShellExt* shellExt = new (std::nothrow) CUruShellExt();
    if (!shellExt) {
        return E_OUTOFMEMORY;
    }

    HRESULT hr = shellExt->QueryInterface(riid, ppv);
    shellExt->Release();
    return hr;
}

IFACEMETHODIMP CUruClassFactory::LockServer(BOOL fLock) {
    if (fLock) {
        InterlockedIncrement(&g_serverLocks);
    } else {
        InterlockedDecrement(&g_serverLocks);
    }
    return S_OK;
}

// ============================================================================
// DLL Entry Point and COM Exports
// ============================================================================

BOOL APIENTRY DllMain(HMODULE hModule, DWORD ul_reason_for_call, LPVOID lpReserved) {
    if (ul_reason_for_call == DLL_PROCESS_ATTACH) {
        g_hInst = hModule;
        DisableThreadLibraryCalls(hModule);
    }
    return TRUE;
}

STDAPI DllGetClassObject(REFCLSID rclsid, REFIID riid, LPVOID* ppv) {
    if (!ppv) return E_POINTER;
    *ppv = nullptr;

    if (IsEqualCLSID(rclsid, CLSID_UruShellExt)) {
        CUruClassFactory* factory = new CUruClassFactory();
        HRESULT hr = factory->QueryInterface(riid, ppv);
        factory->Release();
        return hr;
    }
    return CLASS_E_CLASSNOTAVAILABLE;
}

STDAPI DllCanUnloadNow(void) {
    return (g_serverLocks == 0) ? S_OK : S_FALSE;
}

STDAPI DllRegisterServer(void) {
    wchar_t modulePath[MAX_PATH] = { 0 };
    GetModuleFileNameW(g_hInst, modulePath, MAX_PATH);

    // 1. Purge legacy static subcommands (cmd1..cmd6) that override dynamic extension
    RegDeleteTreeW(HKEY_CURRENT_USER, L"Software\\Classes\\*\\shell\\URU\\shell");
    RegDeleteTreeW(HKEY_CURRENT_USER, L"Software\\Classes\\Directory\\shell\\URU\\shell");
    RegDeleteTreeW(HKEY_CURRENT_USER, L"Software\\Classes\\Folder\\shell\\URU\\shell");
    RegDeleteTreeW(HKEY_CURRENT_USER, L"Software\\Classes\\Drive\\shell\\URU\\shell");

    HKEY hCleanKey;
    if (RegOpenKeyExW(HKEY_CURRENT_USER, L"Software\\Classes\\*\\shell\\URU", 0, KEY_WRITE, &hCleanKey) == ERROR_SUCCESS) {
        RegDeleteValueW(hCleanKey, L"SubCommands");
        RegCloseKey(hCleanKey);
    }
    if (RegOpenKeyExW(HKEY_CURRENT_USER, L"Software\\Classes\\Directory\\shell\\URU", 0, KEY_WRITE, &hCleanKey) == ERROR_SUCCESS) {
        RegDeleteValueW(hCleanKey, L"SubCommands");
        RegCloseKey(hCleanKey);
    }
    if (RegOpenKeyExW(HKEY_CURRENT_USER, L"Software\\Classes\\Folder\\shell\\URU", 0, KEY_WRITE, &hCleanKey) == ERROR_SUCCESS) {
        RegDeleteValueW(hCleanKey, L"SubCommands");
        RegCloseKey(hCleanKey);
    }

    // 2. Register CLSID InprocServer32
    const wchar_t* clsidStr = L"{C57E88F0-24B6-4E87-9B3B-094DE70C15F6}";
    std::wstring clsidKey = std::wstring(L"Software\\Classes\\CLSID\\") + clsidStr;

    HKEY hKey;
    if (RegCreateKeyExW(HKEY_CURRENT_USER, clsidKey.c_str(), 0, nullptr, 0, KEY_WRITE, nullptr, &hKey, nullptr) == ERROR_SUCCESS) {
        const wchar_t desc[] = L"URU Context Menu Shell Extension";
        RegSetValueExW(hKey, nullptr, 0, REG_SZ, (const BYTE*)desc, sizeof(desc));

        HKEY hInprocKey;
        if (RegCreateKeyExW(hKey, L"InprocServer32", 0, nullptr, 0, KEY_WRITE, nullptr, &hInprocKey, nullptr) == ERROR_SUCCESS) {
            RegSetValueExW(hInprocKey, nullptr, 0, REG_SZ, (const BYTE*)modulePath, (DWORD)(wcslen(modulePath) + 1) * sizeof(wchar_t));
            const wchar_t threading[] = L"Apartment";
            RegSetValueExW(hInprocKey, L"ThreadingModel", 0, REG_SZ, (const BYTE*)threading, sizeof(threading));
            RegCloseKey(hInprocKey);
        }
        RegCloseKey(hKey);
    }

    // 3. Register Classic Context Menu Handlers (shellex) for Win10 & Win11 "Show more options"
    const wchar_t* shellexTargets[] = {
        L"Software\\Classes\\*\\shellex\\ContextMenuHandlers\\UruShellExt",
        L"Software\\Classes\\Directory\\shellex\\ContextMenuHandlers\\UruShellExt",
        L"Software\\Classes\\Folder\\shellex\\ContextMenuHandlers\\UruShellExt",
        L"Software\\Classes\\Drive\\shellex\\ContextMenuHandlers\\UruShellExt"
    };

    for (const auto& target : shellexTargets) {
        HKEY hHandlerKey;
        if (RegCreateKeyExW(HKEY_CURRENT_USER, target, 0, nullptr, 0, KEY_WRITE, nullptr, &hHandlerKey, nullptr) == ERROR_SUCCESS) {
            RegSetValueExW(hHandlerKey, nullptr, 0, REG_SZ, (const BYTE*)clsidStr, (DWORD)(wcslen(clsidStr) + 1) * sizeof(wchar_t));
            RegCloseKey(hHandlerKey);
        }
    }

    // 4. Register Modern Windows 11 Context Menu (ExplorerCommandHandler)
    const wchar_t* win11Targets[] = {
        L"Software\\Classes\\*\\shell\\URU",
        L"Software\\Classes\\Directory\\shell\\URU",
        L"Software\\Classes\\Drive\\shell\\URU"
    };

    for (const auto& target : win11Targets) {
        HKEY hShellKey;
        if (RegCreateKeyExW(HKEY_CURRENT_USER, target, 0, nullptr, 0, KEY_WRITE, nullptr, &hShellKey, nullptr) == ERROR_SUCCESS) {
            RegSetValueExW(hShellKey, L"ExplorerCommandHandler", 0, REG_SZ, (const BYTE*)clsidStr, (DWORD)(wcslen(clsidStr) + 1) * sizeof(wchar_t));
            RegCloseKey(hShellKey);
        }
    }

    return S_OK;
}

STDAPI DllUnregisterServer(void) {
    const wchar_t* clsids[] = {
        L"{C57E88F0-24B6-4E87-9B3B-094DE70C15F6}",
        L"{7F38A8D5-3E71-4B96-A69A-7355B8CF826E}"
    };

    HKEY hives[] = { HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE };

    for (HKEY hive : hives) {
        // 1. Clean up CLSIDs
        for (const auto* clsid : clsids) {
            std::wstring clsidKey = std::wstring(L"Software\\Classes\\CLSID\\") + clsid;
            RegDeleteTreeW(hive, clsidKey.c_str());
        }

        // 2. Clean up Modern Context Menu (ExplorerCommandHandler / shell\URU)
        const wchar_t* shellTargets[] = {
            L"Software\\Classes\\*\\shell\\URU",
            L"Software\\Classes\\Directory\\shell\\URU",
            L"Software\\Classes\\Folder\\shell\\URU",
            L"Software\\Classes\\Drive\\shell\\URU",
            L"Software\\Classes\\Directory\\Background\\shell\\URU",
            L"Software\\Classes\\AllFilesystemObjects\\shell\\URU"
        };
        for (const auto* target : shellTargets) {
            RegDeleteTreeW(hive, target);
        }

        // 3. Clean up Classic shellex Handlers (UruShellExt and URU)
        const wchar_t* shellexTargets[] = {
            L"Software\\Classes\\*\\shellex\\ContextMenuHandlers\\UruShellExt",
            L"Software\\Classes\\Directory\\shellex\\ContextMenuHandlers\\UruShellExt",
            L"Software\\Classes\\Folder\\shellex\\ContextMenuHandlers\\UruShellExt",
            L"Software\\Classes\\Drive\\shellex\\ContextMenuHandlers\\UruShellExt",
            L"Software\\Classes\\Directory\\Background\\shellex\\ContextMenuHandlers\\UruShellExt",
            L"Software\\Classes\\AllFilesystemObjects\\shellex\\ContextMenuHandlers\\UruShellExt",
            L"Software\\Classes\\*\\shellex\\ContextMenuHandlers\\URU",
            L"Software\\Classes\\Directory\\shellex\\ContextMenuHandlers\\URU",
            L"Software\\Classes\\Folder\\shellex\\ContextMenuHandlers\\URU",
            L"Software\\Classes\\Drive\\shellex\\ContextMenuHandlers\\URU",
            L"Software\\Classes\\Directory\\Background\\shellex\\ContextMenuHandlers\\URU",
            L"Software\\Classes\\AllFilesystemObjects\\shellex\\ContextMenuHandlers\\URU"
        };
        for (const auto* target : shellexTargets) {
            RegDeleteTreeW(hive, target);
        }
    }

    // 4. Remove from Approved Shell Extensions list
    HKEY hApproved;
    if (RegOpenKeyExW(HKEY_LOCAL_MACHINE, L"SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Shell Extensions\\Approved", 0, KEY_SET_VALUE, &hApproved) == ERROR_SUCCESS) {
        for (const auto* clsid : clsids) {
            RegDeleteValueW(hApproved, clsid);
        }
        RegCloseKey(hApproved);
    }

    // 5. Broadcast notification to Windows Explorer
    SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, nullptr, nullptr);

    return S_OK;
}
