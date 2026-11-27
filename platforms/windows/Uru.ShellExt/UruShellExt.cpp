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

static std::wstring FindUruAppExe() {
    // 1. Check directory of this DLL
    wchar_t dllPath[MAX_PATH] = { 0 };
    if (g_hInst && GetModuleFileNameW(g_hInst, dllPath, MAX_PATH)) {
        wchar_t* lastSlash = wcsrchr(dllPath, L'\\');
        if (lastSlash) {
            *lastSlash = L'\0';
            std::wstring candidate = std::wstring(dllPath) + L"\\UruApp.exe";
            if (GetFileAttributesW(candidate.c_str()) != INVALID_FILE_ATTRIBUTES) {
                return candidate;
            }
        }
    }

    // 2. Check App Paths in registry (HKCU and HKLM)
    const HKEY hives[] = { HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE };
    for (HKEY h : hives) {
        HKEY hKey = nullptr;
        if (RegOpenKeyExW(h, L"SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\App Paths\\UruApp.exe", 0, KEY_READ, &hKey) == ERROR_SUCCESS) {
            wchar_t val[MAX_PATH] = { 0 };
            DWORD dwSize = sizeof(val);
            if (RegQueryValueExW(hKey, nullptr, nullptr, nullptr, (LPBYTE)val, &dwSize) == ERROR_SUCCESS) {
                RegCloseKey(hKey);
                if (GetFileAttributesW(val) != INVALID_FILE_ATTRIBUTES) {
                    return val;
                }
            } else {
                RegCloseKey(hKey);
            }
        }
    }

    // 3. Check URU file association open command in registry
    for (HKEY h : hives) {
        HKEY hKey = nullptr;
        if (RegOpenKeyExW(h, L"Software\\Classes\\URU.Archive.zur\\shell\\open\\command", 0, KEY_READ, &hKey) == ERROR_SUCCESS) {
            wchar_t val[MAX_PATH * 2] = { 0 };
            DWORD dwSize = sizeof(val);
            if (RegQueryValueExW(hKey, nullptr, nullptr, nullptr, (LPBYTE)val, &dwSize) == ERROR_SUCCESS) {
                RegCloseKey(hKey);
                std::wstring cmd = val;
                size_t q1 = cmd.find(L'"');
                if (q1 != std::wstring::npos) {
                    size_t q2 = cmd.find(L'"', q1 + 1);
                    if (q2 != std::wstring::npos) {
                        std::wstring candidate = cmd.substr(q1 + 1, q2 - q1 - 1);
                        if (GetFileAttributesW(candidate.c_str()) != INVALID_FILE_ATTRIBUTES) {
                            return candidate;
                        }
                    }
                }
            } else {
                RegCloseKey(hKey);
            }
        }
    }

    // 4. Check Program Files\URU
    wchar_t pf[MAX_PATH] = { 0 };
    if (SHGetSpecialFolderPathW(nullptr, pf, CSIDL_PROGRAM_FILES, FALSE)) {
        std::wstring candidate = std::wstring(pf) + L"\\URU\\UruApp.exe";
        if (GetFileAttributesW(candidate.c_str()) != INVALID_FILE_ATTRIBUTES) {
            return candidate;
        }
    }

    // 5. Fallback to C:\Program Files\URU\UruApp.exe or C:\URU\UruApp.exe
    if (GetFileAttributesW(L"C:\\Program Files\\URU\\UruApp.exe") != INVALID_FILE_ATTRIBUTES) {
        return L"C:\\Program Files\\URU\\UruApp.exe";
    }
    if (GetFileAttributesW(L"C:\\URU\\UruApp.exe") != INVALID_FILE_ATTRIBUTES) {
        return L"C:\\URU\\UruApp.exe";
    }

    return L"C:\\Program Files\\URU\\UruApp.exe";
}

static std::wstring GetExecutableDirectory() {
    std::wstring appExe = FindUruAppExe();
    size_t lastSlash = appExe.find_last_of(L"\\/");
    if (lastSlash != std::wstring::npos) {
        return appExe.substr(0, lastSlash);
    }
    return L"C:\\Program Files\\URU";
}

static std::wstring FindUruCliExe() {
    std::wstring exeDir = GetExecutableDirectory();
    std::wstring cliCandidate = exeDir + L"\\uru.exe";
    if (GetFileAttributesW(cliCandidate.c_str()) != INVALID_FILE_ATTRIBUTES) {
        return cliCandidate;
    }
    return L"uru.exe";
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
    : m_refCount(1), m_cmdType(cmdType), m_targetPath(targetPath), m_targetPaths(targetPaths), m_hMenuBmp(nullptr) {
    InterlockedIncrement(&g_serverLocks);
    InitIconBitmap();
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

bool CUruShellExt::IsDirectoryPath(const std::wstring& path) {
    DWORD attr = GetFileAttributesW(path.c_str());
    return (attr != INVALID_FILE_ATTRIBUTES) && ((attr & FILE_ATTRIBUTE_DIRECTORY) != 0);
}

bool CUruShellExt::IsArchiveFile(const std::wstring& path) {
    if (IsDirectoryPath(path)) {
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
            EndsWith(lower, L".tar.bz2") ||
            EndsWith(lower, L".tar.xz") ||
            EndsWith(lower, L".tar.lz4") ||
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

static std::wstring FileNameFromPath(const std::wstring& path) {
    std::wstring trimmed = path;
    while (!trimmed.empty() && (trimmed.back() == L'\\' || trimmed.back() == L'/')) {
        trimmed.pop_back();
    }
    size_t lastSlash = trimmed.find_last_of(L"\\/");
    return (lastSlash == std::wstring::npos) ? trimmed : trimmed.substr(lastSlash + 1);
}

std::wstring CUruShellExt::GetCleanArchiveStem(const std::wstring& path) {
    std::wstring name = FileNameFromPath(path);
    std::wstring lower = ToLower(name);
    const wchar_t* compoundExts[] = { L".tar.gz", L".tar.zst", L".tar.bz2", L".tar.xz", L".tar.lz4" };
    for (const wchar_t* ext : compoundExts) {
        size_t elen = wcslen(ext);
        if (lower.size() > elen && lower.compare(lower.size() - elen, elen, ext) == 0) {
            return name.substr(0, name.size() - elen);
        }
    }
    size_t dot = name.find_last_of(L'.');
    if (dot != std::wstring::npos && dot > 0) {
        return name.substr(0, dot);
    }
    return name.empty() ? L"Archive" : name;
}

std::wstring CUruShellExt::GetItemArchiveBaseName(const std::wstring& path) {
    std::wstring name = FileNameFromPath(path);
    if (name.empty()) return L"Archive";
    if (IsDirectoryPath(path)) {
        return name; // Preserve dots inside folder names (e.g. v0.4.2)
    }
    size_t dot = name.find_last_of(L'.');
    if (dot != std::wstring::npos && dot > 0) {
        return name.substr(0, dot);
    }
    return name;
}

std::wstring CUruShellExt::GetParentFolderBaseName(const std::wstring& path) {
    std::wstring trimmed = path;
    while (!trimmed.empty() && (trimmed.back() == L'\\' || trimmed.back() == L'/')) {
        trimmed.pop_back();
    }
    size_t slash = trimmed.find_last_of(L"\\/");
    if (slash == std::wstring::npos) return L"Archive";
    std::wstring parent = trimmed.substr(0, slash);
    std::wstring parentName = FileNameFromPath(parent);
    if (parentName.empty() || parentName.find(L':') != std::wstring::npos) {
        return L"Archive";
    }
    return parentName;
}

UruSelectionKind CUruShellExt::ClassifySelection(
    const std::vector<std::wstring>& paths,
    std::vector<std::wstring>& archivePaths,
    std::vector<std::wstring>& nonArchivePaths) {
    archivePaths.clear();
    nonArchivePaths.clear();
    if (paths.empty()) return UruSelectionKind::None;

    for (const auto& p : paths) {
        if (IsArchiveFile(p)) archivePaths.push_back(p);
        else nonArchivePaths.push_back(p);
    }

    if (paths.size() == 1) {
        return archivePaths.size() == 1 ? UruSelectionKind::SingleArchive : UruSelectionKind::SingleFolderOrFile;
    }
    if (archivePaths.size() == paths.size()) return UruSelectionKind::MultipleArchives;
    if (nonArchivePaths.empty() == false && archivePaths.empty()) return UruSelectionKind::MultipleFoldersOrFiles;
    return UruSelectionKind::MixedSelection;
}

std::wstring CUruShellExt::WriteBatchListTempFile(const std::vector<std::wstring>& paths) {
    wchar_t tempDir[MAX_PATH] = { 0 };
    if (!GetTempPathW(MAX_PATH, tempDir)) return L"";

    wchar_t fileName[128] = { 0 };
    swprintf_s(fileName, L"uru_batch_%lu_%llu.lst", GetCurrentProcessId(), GetTickCount64());
    std::wstring outPath = std::wstring(tempDir) + fileName;

    std::string utf8Body;
    for (const auto& wp : paths) {
        int needed = WideCharToMultiByte(CP_UTF8, 0, wp.c_str(), (int)wp.size(), nullptr, 0, nullptr, nullptr);
        if (needed > 0) {
            std::string line(needed, '\0');
            WideCharToMultiByte(CP_UTF8, 0, wp.c_str(), (int)wp.size(), &line[0], needed, nullptr, nullptr);
            utf8Body += line;
            utf8Body += "\r\n";
        }
    }

    FILE* fp = _wfopen(outPath.c_str(), L"wb");
    if (!fp) return L"";
    fwrite(utf8Body.data(), 1, utf8Body.size(), fp);
    fclose(fp);
    return outPath;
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
    // 1. Prefer ShellExecuteExW in Explorer shell extensions for proper UAC & desktop session routing
    SHELLEXECUTEINFOW sei = { sizeof(sei) };
    sei.fMask = SEE_MASK_NOZONECHECKS | SEE_MASK_FLAG_NO_UI;
    sei.lpFile = appPath.c_str();
    sei.lpParameters = arguments.c_str();
    sei.lpDirectory = workDir.empty() ? nullptr : workDir.c_str();
    sei.nShow = silent ? SW_HIDE : SW_SHOWNORMAL;

    if (ShellExecuteExW(&sei)) {
        return;
    }

    // 2. Robust fallback to CreateProcessW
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
    m_addedCmdMap.clear();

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

    // Immediately reject shortcuts (.lnk, .url) and non-filesystem virtual items
    for (const auto& p : m_targetPaths) {
        if (EndsWith(ToLower(p), L".lnk") || EndsWith(ToLower(p), L".url") ||
            GetFileAttributesW(p.c_str()) == INVALID_FILE_ATTRIBUTES) {
            m_targetPaths.clear();
            m_targetPath.clear();
            return E_FAIL;
        }
    }

    if (!m_targetPaths.empty()) {
        m_targetPath = m_targetPaths[0];
    }

    return S_OK;
}

// ============================================================================
// IContextMenu & IContextMenu3 Implementation (Classic Windows Explorer)
// ============================================================================

struct UruShellSettings {
    bool IntegrateShell = true;
    bool IconsInMenu = true;
    bool CascadedMenu = true;
    bool MenuOpenArchive = true;
    bool MenuExtractFiles = true;
    bool MenuExtractHere = true;
    bool MenuExtractToFolder = true;
    bool MenuTestArchive = true;
    bool MenuAddToArchive = true;
    bool MenuAddToZur = true;
    bool MenuAddToZip = true;
};

static UruShellSettings LoadShellSettings() {
    UruShellSettings s;
    wchar_t path[MAX_PATH] = { 0 };
    if (SHGetSpecialFolderPathW(nullptr, path, CSIDL_APPDATA, FALSE)) {
        std::wstring jsonPath = std::wstring(path) + L"\\URU\\settings.json";
        FILE* fp = _wfopen(jsonPath.c_str(), L"rb");
        if (!fp) {
            std::wstring localPath = GetExecutableDirectory() + L"\\settings.json";
            fp = _wfopen(localPath.c_str(), L"rb");
        }
        if (fp) {
            fseek(fp, 0, SEEK_END);
            long len = ftell(fp);
            fseek(fp, 0, SEEK_SET);
            if (len > 0 && len < 65536) {
                std::string content(len, '\0');
                fread(&content[0], 1, len, fp);
                fclose(fp);

                auto checkBool = [&](const char* key, bool& target) {
                    size_t pos = content.find(key);
                    if (pos != std::string::npos) {
                        size_t colon = content.find(':', pos);
                        if (colon != std::string::npos) {
                            size_t t = content.find("true", colon);
                            size_t f = content.find("false", colon);
                            if (t != std::string::npos && (f == std::string::npos || t < f)) {
                                target = true;
                            } else if (f != std::string::npos) {
                                target = false;
                            }
                        }
                    }
                };

                checkBool("\"IntegrateShell\"", s.IntegrateShell);
                checkBool("\"IconsInMenu\"", s.IconsInMenu);
                checkBool("\"CascadedMenu\"", s.CascadedMenu);
                checkBool("\"MenuOpenArchive\"", s.MenuOpenArchive);
                checkBool("\"MenuExtractFiles\"", s.MenuExtractFiles);
                checkBool("\"MenuExtractHere\"", s.MenuExtractHere);
                checkBool("\"MenuExtractToFolder\"", s.MenuExtractToFolder);
                checkBool("\"MenuTestArchive\"", s.MenuTestArchive);
                checkBool("\"MenuAddToArchive\"", s.MenuAddToArchive);
                checkBool("\"MenuAddToZur\"", s.MenuAddToZur);
                checkBool("\"MenuAddToZip\"", s.MenuAddToZip);
                return s;
            }
            fclose(fp);
        }
    }
    return s;
}


enum class UruStringId {
    OpenWithUru,
    ExtractFiles,
    ExtractHere,
    ExtractFolderPrefix,
    TestIntegrity,
    AddArchive,
    AddZurPrefix,
    AddZipPrefix,
    OpenFolderInUru,
    GroupCompressSeparate,
    GroupCompressSingle,
    GroupExtractBatch,
    BatchExtractSeparate,
    BatchExtractSeparatePick,
    BatchExtractMerged,
    BatchExtractHere,
    BatchTest,
    BatchAddSeparateZur,
    BatchAddSeparateZip,
    BatchAddSeparate7z,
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
                case UruStringId::OpenFolderInUru: return L"Diesen Ordner in URU \u00f6ffnen";
                case UruStringId::GroupCompressSeparate: return L"Jedes Element in separates Archiv umwandeln";
                case UruStringId::GroupCompressSingle: return L"Alle Elemente in ein Archiv packen";
                case UruStringId::GroupExtractBatch: return L"Alle ausgew\u00e4hlten Archive entpacken";
                case UruStringId::BatchExtractSeparate: return L"Jedes Archiv in eigenen Ordner entpacken (*\\)";
                case UruStringId::BatchExtractSeparatePick: return L"Jedes Archiv in eigene Ordner entpacken nach...";
                case UruStringId::BatchExtractMerged: return L"Alle Archive in einen gemeinsamen Ordner entpacken...";
                case UruStringId::BatchExtractHere: return L"Alle hier entpacken";
                case UruStringId::BatchTest: return L"Alle ausgew\u00e4hlten Archive testen";
                case UruStringId::BatchAddSeparateZur: return L"Jedes als .ZUR (*.zur)";
                case UruStringId::BatchAddSeparateZip: return L"Jedes als .ZIP (*.zip)";
                case UruStringId::BatchAddSeparate7z: return L"Jedes als .7z (*.7z)";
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
                case UruStringId::OpenFolderInUru: return L"Abrir carpeta en URU";
                case UruStringId::GroupCompressSeparate: return L"Convertir cada elemento en archivo separado";
                case UruStringId::GroupCompressSingle: return L"Comprimir todos en un solo archivo";
                case UruStringId::GroupExtractBatch: return L"Extraer todos los archivos seleccionados";
                case UruStringId::BatchExtractSeparate: return L"Extraer cada archivo en su carpeta (*\\)";
                case UruStringId::BatchExtractSeparatePick: return L"Extraer cada archivo en carpetas separadas en...";
                case UruStringId::BatchExtractMerged: return L"Extraer todos en una sola carpeta...";
                case UruStringId::BatchExtractHere: return L"Extraer todo aqu\u00ed";
                case UruStringId::BatchTest: return L"Probar integridad de todos los archivos";
                case UruStringId::BatchAddSeparateZur: return L"Cada uno como .ZUR (*.zur)";
                case UruStringId::BatchAddSeparateZip: return L"Cada uno como .ZIP (*.zip)";
                case UruStringId::BatchAddSeparate7z: return L"Cada uno como .7z (*.7z)";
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
                case UruStringId::OpenFolderInUru: return L"Ouvrir ce dossier dans URU";
                case UruStringId::GroupCompressSeparate: return L"Convertir chaque \u00e9l\u00e9ment en archive s\u00e9par\u00e9e";
                case UruStringId::GroupCompressSingle: return L"Compresser tout dans une seule archive";
                case UruStringId::GroupExtractBatch: return L"Extraire toutes les archives s\u00e9lectionn\u00e9es";
                case UruStringId::BatchExtractSeparate: return L"Extraire chaque archive dans un dossier s\u00e9par\u00e9 (*\\)";
                case UruStringId::BatchExtractSeparatePick: return L"Extraire chaque archive dans des dossiers s\u00e9par\u00e9s vers...";
                case UruStringId::BatchExtractMerged: return L"Extraire toutes les archives dans un seul dossier...";
                case UruStringId::BatchExtractHere: return L"Extraire tout ici";
                case UruStringId::BatchTest: return L"Tester l'int\u00e9grit\u00e9 de toutes les archives";
                case UruStringId::BatchAddSeparateZur: return L"Chacun en .ZUR (*.zur)";
                case UruStringId::BatchAddSeparateZip: return L"Chacun en .ZIP (*.zip)";
                case UruStringId::BatchAddSeparate7z: return L"Chacun en .7z (*.7z)";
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
                case UruStringId::OpenFolderInUru: return L"URU \u3067\u3053\u306e\u30d5\u30a9\u30eb\u30c0\u30fc\u3092\u958b\u304f";
                case UruStringId::GroupCompressSeparate: return L"\u5404\u9805\u76ee\u3092\u500b\u5225\u306e\u30a2\u30fc\u30ab\u30a4\u30d6\u306b\u5727\u7e2e";
                case UruStringId::GroupCompressSingle: return L"\u3059\u3079\u3066\u30921\u3064\u306e\u30a2\u30fc\u30ab\u30a4\u30d6\u306b\u5727\u7e2e";
                case UruStringId::GroupExtractBatch: return L"\u9078\u629e\u3057\u305f\u3059\u3079\u3066\u306e\u30a2\u30fc\u30ab\u30a4\u30d6\u3092\u5c55\u958b";
                case UruStringId::BatchExtractSeparate: return L"\u5404\u30a2\u30fc\u30ab\u30a4\u30d6\u3092\u500b\u5225\u306e\u30d5\u30a9\u30eb\u30c0\u306b\u5c55\u958b (*\\)";
                case UruStringId::BatchExtractSeparatePick: return L"\u6307\u5b9a\u5148\u306e\u500b\u5225\u30d5\u30a9\u30eb\u30c0\u306b\u5c55\u958b...";
                case UruStringId::BatchExtractMerged: return L"\u3059\u3079\u3066\u30921\u3064\u306e\u30d5\u30a9\u30eb\u30c0\u306b\u5c55\u958b...";
                case UruStringId::BatchExtractHere: return L"\u3059\u3079\u3066\u3053\u3053\u306b\u5c55\u958b";
                case UruStringId::BatchTest: return L"\u3059\u3079\u3066\u306e\u30a2\u30fc\u30ab\u30a4\u30d6\u3092\u691c\u8a3c";
                case UruStringId::BatchAddSeparateZur: return L"\u5404\u9805\u76ee\u3092 .ZUR (*.zur)";
                case UruStringId::BatchAddSeparateZip: return L"\u5404\u9805\u76ee\u3092 .ZIP (*.zip)";
                case UruStringId::BatchAddSeparate7z: return L"\u5404\u9805\u76ee\u3092 .7z (*.7z)";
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
                case UruStringId::OpenFolderInUru: return L"\u5728 URU \u4e2d\u6253\u5f00\u6b64\u6587\u4ef6\u5939";
                case UruStringId::GroupCompressSeparate: return L"\u5c06\u6bcf\u4e2a\u9879\u76ee\u538b\u7f29\u4e3a\u5355\u72ec\u7684\u5f52\u6863";
                case UruStringId::GroupCompressSingle: return L"\u5c06\u6240\u6709\u9879\u76ee\u538b\u7f29\u4e3a\u5355\u4e2a\u5f52\u6863";
                case UruStringId::GroupExtractBatch: return L"\u89e3\u538b\u6240\u6709\u9009\u4e2d\u7684\u5f52\u6863";
                case UruStringId::BatchExtractSeparate: return L"\u6bcf\u4e2a\u5f52\u6863\u89e3\u538b\u5230\u72ec\u7acb\u6587\u4ef6\u5939 (*\\)";
                case UruStringId::BatchExtractSeparatePick: return L"\u6bcf\u4e2a\u5f52\u6863\u89e3\u538b\u5230\u6307\u5b9a\u76ee\u5f55\u7684\u72ec\u7acb\u6587\u4ef6\u5939...";
                case UruStringId::BatchExtractMerged: return L"\u5c06\u6240\u6709\u5f52\u6863\u89e3\u538b\u5230\u540c\u4e00\u6587\u4ef6\u5939...";
                case UruStringId::BatchExtractHere: return L"\u5168\u90e8\u89e3\u538b\u5230\u6b64\u5904";
                case UruStringId::BatchTest: return L"\u6d4b\u8bd5\u6240\u6709\u5f52\u6863\u5b8c\u6574\u6027";
                case UruStringId::BatchAddSeparateZur: return L"\u6bcf\u9879\u4fdd\u5b58\u4e3a .ZUR (*.zur)";
                case UruStringId::BatchAddSeparateZip: return L"\u6bcf\u9879\u4fdd\u5b58\u4e3a .ZIP (*.zip)";
                case UruStringId::BatchAddSeparate7z: return L"\u6bcf\u9879\u4fdd\u5b58\u4e3a .7z (*.7z)";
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
                case UruStringId::OpenFolderInUru: return L"Open folder in URU";
                case UruStringId::GroupCompressSeparate: return L"Convert each to separate archive";
                case UruStringId::GroupCompressSingle: return L"Compress all into single archive";
                case UruStringId::GroupExtractBatch: return L"Extract all selected archives";
                case UruStringId::BatchExtractSeparate: return L"Each archive to separate folders (*\\)";
                case UruStringId::BatchExtractSeparatePick: return L"Each archive to separate folders in...";
                case UruStringId::BatchExtractMerged: return L"All archives into a single folder...";
                case UruStringId::BatchExtractHere: return L"Extract Here (All)";
                case UruStringId::BatchTest: return L"Test all selected archives";
                case UruStringId::BatchAddSeparateZur: return L"Each as .ZUR (*.zur)";
                case UruStringId::BatchAddSeparateZip: return L"Each as .ZIP (*.zip)";
                case UruStringId::BatchAddSeparate7z: return L"Each as .7z (*.7z)";
                case UruStringId::ToolTip: return L"Universal aRchiving Utility";
            }
            break;
    }
    return L"";
}

static bool ContainsShortcutPath(const std::vector<std::wstring>& paths) {
    for (const auto& p : paths) {
        std::wstring lower = ToLower(p);
        if (EndsWith(lower, L".lnk") || EndsWith(lower, L".url")) {
            return true;
        }
    }
    return false;
}

static std::wstring QuoteArg(const std::wstring& s) {
    return L"\"" + s + L"\"";
}

static std::wstring ParentDirectoryOf(const std::wstring& path) {
    std::wstring trimmed = path;
    while (!trimmed.empty() && (trimmed.back() == L'\\' || trimmed.back() == L'/')) {
        trimmed.pop_back();
    }
    size_t slash = trimmed.find_last_of(L"\\/");
    if (slash == std::wstring::npos) return L"";
    std::wstring parent = trimmed.substr(0, slash);
    if (parent.size() == 2 && parent[1] == L':') {
        parent += L"\\";
    }
    return parent;
}

static void InsertLeafCmd(
    HMENU hMenu,
    UINT& cmdOffset,
    UINT idCmdFirst,
    const std::wstring& text,
    HBITMAP hBmp,
    UruCommandType cmdType,
    std::map<UINT, UruCommandType>& cmdMap) {
    MENUITEMINFOW mii = { sizeof(mii) };
    mii.fMask = MIIM_STRING | MIIM_ID;
    mii.wID = idCmdFirst + cmdOffset;
    mii.dwTypeData = const_cast<LPWSTR>(text.c_str());
    if (hBmp) {
        mii.fMask |= MIIM_BITMAP;
        mii.hbmpItem = hBmp;
    }
    InsertMenuItemW(hMenu, GetMenuItemCount(hMenu), TRUE, &mii);
    cmdMap[cmdOffset] = cmdType;
    cmdOffset++;
}

static void InsertSubPopup(
    HMENU hParent,
    HMENU hChild,
    const std::wstring& text,
    HBITMAP hBmp) {
    MENUITEMINFOW mii = { sizeof(mii) };
    mii.fMask = MIIM_STRING | MIIM_SUBMENU;
    mii.dwTypeData = const_cast<LPWSTR>(text.c_str());
    mii.hSubMenu = hChild;
    if (hBmp) {
        mii.fMask |= MIIM_BITMAP;
        mii.hbmpItem = hBmp;
    }
    InsertMenuItemW(hParent, GetMenuItemCount(hParent), TRUE, &mii);
}

static void InsertSeparatorItem(HMENU hMenu) {
    MENUITEMINFOW mii = { sizeof(mii) };
    mii.fMask = MIIM_FTYPE;
    mii.fType = MFT_SEPARATOR;
    InsertMenuItemW(hMenu, GetMenuItemCount(hMenu), TRUE, &mii);
}

static HMENU BuildCompressSeparatePopup(
    UINT& cmdOffset,
    UINT idCmdFirst,
    HBITMAP bmpToUse,
    std::map<UINT, UruCommandType>& cmdMap) {
    HMENU hPopup = CreatePopupMenu();
    if (!hPopup) return nullptr;
    InsertLeafCmd(hPopup, cmdOffset, idCmdFirst, GetLocalizedString(UruStringId::BatchAddSeparateZur), bmpToUse, UruCommandType::BatchAddSeparateZur, cmdMap);
    InsertLeafCmd(hPopup, cmdOffset, idCmdFirst, GetLocalizedString(UruStringId::BatchAddSeparateZip), bmpToUse, UruCommandType::BatchAddSeparateZip, cmdMap);
    InsertLeafCmd(hPopup, cmdOffset, idCmdFirst, GetLocalizedString(UruStringId::BatchAddSeparate7z), bmpToUse, UruCommandType::BatchAddSeparate7z, cmdMap);
    return hPopup;
}

static HMENU BuildCompressSinglePopup(
    UINT& cmdOffset,
    UINT idCmdFirst,
    const std::wstring& singleTargetBase,
    HBITMAP bmpToUse,
    const UruShellSettings& cfg,
    std::map<UINT, UruCommandType>& cmdMap) {
    HMENU hPopup = CreatePopupMenu();
    if (!hPopup) return nullptr;
    if (cfg.MenuAddToZur) {
        InsertLeafCmd(hPopup, cmdOffset, idCmdFirst, GetLocalizedString(UruStringId::AddZurPrefix, singleTargetBase), bmpToUse, UruCommandType::AddZur, cmdMap);
    }
    if (cfg.MenuAddToZip) {
        InsertLeafCmd(hPopup, cmdOffset, idCmdFirst, GetLocalizedString(UruStringId::AddZipPrefix, singleTargetBase), bmpToUse, UruCommandType::AddZip, cmdMap);
    }
    if (cfg.MenuAddToArchive || GetMenuItemCount(hPopup) == 0) {
        InsertLeafCmd(hPopup, cmdOffset, idCmdFirst, GetLocalizedString(UruStringId::AddArchive), bmpToUse, UruCommandType::AddDialog, cmdMap);
    }
    return hPopup;
}

static HMENU BuildExtractBatchPopup(
    UINT& cmdOffset,
    UINT idCmdFirst,
    HBITMAP bmpToUse,
    std::map<UINT, UruCommandType>& cmdMap) {
    HMENU hPopup = CreatePopupMenu();
    if (!hPopup) return nullptr;
    InsertLeafCmd(hPopup, cmdOffset, idCmdFirst, GetLocalizedString(UruStringId::BatchExtractSeparate), bmpToUse, UruCommandType::BatchExtractSeparate, cmdMap);
    InsertLeafCmd(hPopup, cmdOffset, idCmdFirst, GetLocalizedString(UruStringId::BatchExtractSeparatePick), bmpToUse, UruCommandType::BatchExtractSeparatePick, cmdMap);
    InsertLeafCmd(hPopup, cmdOffset, idCmdFirst, GetLocalizedString(UruStringId::BatchExtractMerged), bmpToUse, UruCommandType::BatchExtractMerged, cmdMap);
    InsertLeafCmd(hPopup, cmdOffset, idCmdFirst, GetLocalizedString(UruStringId::BatchExtractHere), bmpToUse, UruCommandType::BatchExtractHere, cmdMap);
    return hPopup;
}

IFACEMETHODIMP CUruShellExt::QueryContextMenu(HMENU hmenu, UINT indexMenu, UINT idCmdFirst, UINT idCmdLast, UINT uFlags) {
    m_addedCmdMap.clear();

    if (uFlags & CMF_DEFAULTONLY) {
        return MAKE_HRESULT(SEVERITY_SUCCESS, 0, 0);
    }

    std::vector<std::wstring> paths = m_targetPaths;
    if (paths.empty() && !m_targetPath.empty()) {
        paths.push_back(m_targetPath);
    }
    if (paths.empty() || ContainsShortcutPath(paths)) {
        return MAKE_HRESULT(SEVERITY_SUCCESS, 0, 0);
    }

    UruShellSettings cfg = LoadShellSettings();
    if (!cfg.IntegrateShell) {
        return MAKE_HRESULT(SEVERITY_SUCCESS, 0, 0);
    }

    HMENU hSubMenu = CreatePopupMenu();
    if (!hSubMenu) {
        return E_FAIL;
    }

    HBITMAP bmpToUse = cfg.IconsInMenu ? m_hMenuBmp : nullptr;
    std::vector<std::wstring> archivePaths;
    std::vector<std::wstring> nonArchivePaths;
    UruSelectionKind kind = ClassifySelection(paths, archivePaths, nonArchivePaths);
    UINT cmdOffset = 0;

    if (kind == UruSelectionKind::SingleArchive) {
        std::wstring arcStem = GetCleanArchiveStem(paths[0]);
        if (cfg.MenuOpenArchive) {
            InsertLeafCmd(hSubMenu, cmdOffset, idCmdFirst, GetLocalizedString(UruStringId::OpenWithUru), bmpToUse, UruCommandType::OpenArchive, m_addedCmdMap);
        }
        if (cfg.MenuExtractFiles) {
            InsertLeafCmd(hSubMenu, cmdOffset, idCmdFirst, GetLocalizedString(UruStringId::ExtractFiles), bmpToUse, UruCommandType::ExtractDialog, m_addedCmdMap);
        }
        if (cfg.MenuExtractHere) {
            InsertLeafCmd(hSubMenu, cmdOffset, idCmdFirst, GetLocalizedString(UruStringId::ExtractHere), bmpToUse, UruCommandType::ExtractHere, m_addedCmdMap);
        }
        if (cfg.MenuExtractToFolder) {
            InsertLeafCmd(hSubMenu, cmdOffset, idCmdFirst, GetLocalizedString(UruStringId::ExtractFolderPrefix, arcStem), bmpToUse, UruCommandType::ExtractSubfolder, m_addedCmdMap);
        }
        if (cfg.MenuTestArchive) {
            InsertLeafCmd(hSubMenu, cmdOffset, idCmdFirst, GetLocalizedString(UruStringId::TestIntegrity), bmpToUse, UruCommandType::TestArchive, m_addedCmdMap);
        }
    } else if (kind == UruSelectionKind::SingleFolderOrFile) {
        std::wstring itemBase = GetItemArchiveBaseName(paths[0]);
        if (IsDirectoryPath(paths[0])) {
            InsertLeafCmd(hSubMenu, cmdOffset, idCmdFirst, GetLocalizedString(UruStringId::OpenFolderInUru), bmpToUse, UruCommandType::OpenFolder, m_addedCmdMap);
        }
        if (cfg.MenuAddToZur) {
            InsertLeafCmd(hSubMenu, cmdOffset, idCmdFirst, GetLocalizedString(UruStringId::AddZurPrefix, itemBase), bmpToUse, UruCommandType::AddZur, m_addedCmdMap);
        }
        if (cfg.MenuAddToZip) {
            InsertLeafCmd(hSubMenu, cmdOffset, idCmdFirst, GetLocalizedString(UruStringId::AddZipPrefix, itemBase), bmpToUse, UruCommandType::AddZip, m_addedCmdMap);
        }
        if (cfg.MenuAddToArchive) {
            InsertLeafCmd(hSubMenu, cmdOffset, idCmdFirst, GetLocalizedString(UruStringId::AddArchive), bmpToUse, UruCommandType::AddDialog, m_addedCmdMap);
        }
    } else if (kind == UruSelectionKind::MultipleArchives) {
        if (HMENU hExtractPop = BuildExtractBatchPopup(cmdOffset, idCmdFirst, bmpToUse, m_addedCmdMap)) {
            InsertSubPopup(hSubMenu, hExtractPop, GetLocalizedString(UruStringId::GroupExtractBatch), bmpToUse);
        }
        if (cfg.MenuTestArchive) {
            InsertLeafCmd(hSubMenu, cmdOffset, idCmdFirst, GetLocalizedString(UruStringId::BatchTest), bmpToUse, UruCommandType::BatchTest, m_addedCmdMap);
        }
    } else if (kind == UruSelectionKind::MultipleFoldersOrFiles) {
        std::wstring parentBase = GetParentFolderBaseName(paths[0]);
        if (HMENU hSepPop = BuildCompressSeparatePopup(cmdOffset, idCmdFirst, bmpToUse, m_addedCmdMap)) {
            InsertSubPopup(hSubMenu, hSepPop, GetLocalizedString(UruStringId::GroupCompressSeparate), bmpToUse);
        }
        if (HMENU hSinglePop = BuildCompressSinglePopup(cmdOffset, idCmdFirst, parentBase, bmpToUse, cfg, m_addedCmdMap)) {
            InsertSubPopup(hSubMenu, hSinglePop, GetLocalizedString(UruStringId::GroupCompressSingle), bmpToUse);
        }
    } else if (kind == UruSelectionKind::MixedSelection) {
        std::wstring parentBase = GetParentFolderBaseName(paths[0]);
        if (HMENU hSepPop = BuildCompressSeparatePopup(cmdOffset, idCmdFirst, bmpToUse, m_addedCmdMap)) {
            InsertSubPopup(hSubMenu, hSepPop, GetLocalizedString(UruStringId::GroupCompressSeparate), bmpToUse);
        }
        if (HMENU hSinglePop = BuildCompressSinglePopup(cmdOffset, idCmdFirst, parentBase, bmpToUse, cfg, m_addedCmdMap)) {
            InsertSubPopup(hSubMenu, hSinglePop, GetLocalizedString(UruStringId::GroupCompressSingle), bmpToUse);
        }
        InsertSeparatorItem(hSubMenu);
        if (HMENU hExtractPop = BuildExtractBatchPopup(cmdOffset, idCmdFirst, bmpToUse, m_addedCmdMap)) {
            InsertSubPopup(hSubMenu, hExtractPop, GetLocalizedString(UruStringId::GroupExtractBatch), bmpToUse);
        }
        if (cfg.MenuTestArchive) {
            InsertLeafCmd(hSubMenu, cmdOffset, idCmdFirst, GetLocalizedString(UruStringId::BatchTest), bmpToUse, UruCommandType::BatchTest, m_addedCmdMap);
        }
    }

    if (cmdOffset == 0) {
        DestroyMenu(hSubMenu);
        return MAKE_HRESULT(SEVERITY_SUCCESS, 0, 0);
    }

    MENUITEMINFOW mii = { sizeof(mii) };
    mii.fMask = MIIM_STRING | MIIM_SUBMENU;
    mii.dwTypeData = const_cast<LPWSTR>(L"URU");
    mii.hSubMenu = hSubMenu;

    if (bmpToUse) {
        mii.fMask |= MIIM_BITMAP;
        mii.hbmpItem = bmpToUse;
    }

    if (!InsertMenuItemW(hmenu, indexMenu, TRUE, &mii)) {
        DestroyMenu(hSubMenu);
        return HRESULT_FROM_WIN32(GetLastError());
    }

    return MAKE_HRESULT(SEVERITY_SUCCESS, 0, cmdOffset);
}

void CUruShellExt::ExecuteCommandAction(UruCommandType action, const std::vector<std::wstring>& rawPaths) {
    if (rawPaths.empty() || ContainsShortcutPath(rawPaths)) {
        return;
    }

    std::wstring appExe = FindUruAppExe();
    std::wstring firstPath = rawPaths[0];
    std::wstring parentDir = ParentDirectoryOf(firstPath);

    std::vector<std::wstring> archivePaths;
    std::vector<std::wstring> nonArchivePaths;
    ClassifySelection(rawPaths, archivePaths, nonArchivePaths);

    std::wstring singleArchive = archivePaths.empty() ? firstPath : archivePaths[0];
    std::wstring singleArcStem = GetCleanArchiveStem(singleArchive);
    std::wstring singleArcParent = ParentDirectoryOf(singleArchive);
    std::wstring mergedBase = rawPaths.size() > 1 ? GetParentFolderBaseName(firstPath) : GetItemArchiveBaseName(firstPath);

    auto launchWithBatchOrInline = [&](const std::wstring& prefixArgs, const std::vector<std::wstring>& listPaths, const std::wstring& workDir) {
        std::wstring args = prefixArgs;
        if (listPaths.size() >= 2) {
            std::wstring lst = WriteBatchListTempFile(listPaths);
            if (!lst.empty()) {
                args += L" --batch-list " + QuoteArg(lst);
                LaunchProcess(appExe, args, workDir, false);
                return;
            }
        }
        for (const auto& p : listPaths) {
            args += L" " + QuoteArg(p);
        }
        LaunchProcess(appExe, args, workDir, false);
    };

    switch (action) {
        case UruCommandType::OpenArchive:
            LaunchProcess(appExe, QuoteArg(singleArchive), singleArcParent, false);
            break;
        case UruCommandType::ExtractDialog:
            LaunchProcess(appExe, L"--extract " + QuoteArg(singleArchive), singleArcParent, false);
            break;
        case UruCommandType::ExtractHere:
            LaunchProcess(appExe, L"--progress-extract " + QuoteArg(singleArchive) + L" \".\"", singleArcParent, false);
            break;
        case UruCommandType::ExtractSubfolder: {
            std::wstring destDir = singleArcParent + L"\\" + singleArcStem;
            LaunchProcess(appExe, L"--progress-extract " + QuoteArg(singleArchive) + L" " + QuoteArg(destDir), singleArcParent, false);
            break;
        }
        case UruCommandType::TestArchive:
            LaunchProcess(appExe, L"--progress-test " + QuoteArg(singleArchive), singleArcParent, false);
            break;
        case UruCommandType::OpenFolder:
            LaunchProcess(appExe, QuoteArg(firstPath), firstPath, false);
            break;
        case UruCommandType::AddDialog:
            launchWithBatchOrInline(L"--add", rawPaths, parentDir);
            break;
        case UruCommandType::AddZur: {
            std::wstring targetArc = parentDir + L"\\" + mergedBase + L".zur";
            launchWithBatchOrInline(L"--progress-add " + QuoteArg(targetArc), rawPaths, parentDir);
            break;
        }
        case UruCommandType::AddZip: {
            std::wstring targetArc = parentDir + L"\\" + mergedBase + L".zip";
            launchWithBatchOrInline(L"--progress-add " + QuoteArg(targetArc), rawPaths, parentDir);
            break;
        }
        case UruCommandType::BatchAddSeparateZur:
            launchWithBatchOrInline(L"--batch-add-separate --format zur", rawPaths, parentDir);
            break;
        case UruCommandType::BatchAddSeparateZip:
            launchWithBatchOrInline(L"--batch-add-separate --format zip", rawPaths, parentDir);
            break;
        case UruCommandType::BatchAddSeparate7z:
            launchWithBatchOrInline(L"--batch-add-separate --format 7z", rawPaths, parentDir);
            break;
        case UruCommandType::BatchExtractSeparate:
            if (!archivePaths.empty()) {
                launchWithBatchOrInline(L"--batch-extract-separate", archivePaths, singleArcParent);
            }
            break;
        case UruCommandType::BatchExtractSeparatePick:
            if (!archivePaths.empty()) {
                launchWithBatchOrInline(L"--batch-extract-separate --pick-root", archivePaths, singleArcParent);
            }
            break;
        case UruCommandType::BatchExtractMerged:
            if (!archivePaths.empty()) {
                launchWithBatchOrInline(L"--batch-extract-single", archivePaths, singleArcParent);
            }
            break;
        case UruCommandType::BatchExtractHere:
            if (!archivePaths.empty()) {
                launchWithBatchOrInline(L"--batch-extract-separate --here", archivePaths, singleArcParent);
            }
            break;
        case UruCommandType::BatchTest:
            if (!archivePaths.empty()) {
                launchWithBatchOrInline(L"--batch-test", archivePaths, singleArcParent);
            }
            break;
        default:
            break;
    }
}

IFACEMETHODIMP CUruShellExt::InvokeCommand(LPCMINVOKECOMMANDINFO pici) {
    if (!pici) return E_POINTER;

    UruCommandType action = UruCommandType::Root;
    if (HIWORD(pici->lpVerb) == 0) {
        UINT offset = LOWORD(pici->lpVerb);
        auto it = m_addedCmdMap.find(offset);
        if (it == m_addedCmdMap.end()) {
            return E_FAIL;
        }
        action = it->second;
    } else {
        LPCSTR pszVerb = pici->lpVerb;
        struct VerbEntry { const char* verb; UruCommandType cmd; };
        static const VerbEntry kVerbs[] = {
            { "uru.open", UruCommandType::OpenArchive },
            { "uru.extract", UruCommandType::ExtractDialog },
            { "uru.extracthere", UruCommandType::ExtractHere },
            { "uru.extractfolder", UruCommandType::ExtractSubfolder },
            { "uru.test", UruCommandType::TestArchive },
            { "uru.openfolder", UruCommandType::OpenFolder },
            { "uru.add", UruCommandType::AddDialog },
            { "uru.addzur", UruCommandType::AddZur },
            { "uru.addzip", UruCommandType::AddZip },
            { "uru.batch.addzur", UruCommandType::BatchAddSeparateZur },
            { "uru.batch.addzip", UruCommandType::BatchAddSeparateZip },
            { "uru.batch.add7z", UruCommandType::BatchAddSeparate7z },
            { "uru.batch.extractsep", UruCommandType::BatchExtractSeparate },
            { "uru.batch.extractseppick", UruCommandType::BatchExtractSeparatePick },
            { "uru.batch.extractmerged", UruCommandType::BatchExtractMerged },
            { "uru.batch.extracthere", UruCommandType::BatchExtractHere },
            { "uru.batch.test", UruCommandType::BatchTest },
        };
        bool matched = false;
        for (const auto& entry : kVerbs) {
            if (_stricmp(pszVerb, entry.verb) == 0) {
                action = entry.cmd;
                matched = true;
                break;
            }
        }
        if (!matched) return E_FAIL;
    }

    std::vector<std::wstring> paths = m_targetPaths;
    if (paths.empty() && !m_targetPath.empty()) {
        paths.push_back(m_targetPath);
    }
    ExecuteCommandAction(action, paths);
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

    std::wstring arcStem = L"Archive";
    std::wstring addBase = L"Archive";
    if (!paths.empty()) {
        std::vector<std::wstring> arcPaths, nonArcPaths;
        ClassifySelection(paths, arcPaths, nonArcPaths);
        if (!arcPaths.empty()) {
            arcStem = GetCleanArchiveStem(arcPaths[0]);
        } else {
            arcStem = GetCleanArchiveStem(paths[0]);
        }
        addBase = paths.size() > 1 ? GetParentFolderBaseName(paths[0]) : GetItemArchiveBaseName(paths[0]);
    }

    std::wstring title;
    switch (m_cmdType) {
        case UruCommandType::Root: title = L"URU"; break;
        case UruCommandType::GroupCompressSeparate: title = GetLocalizedString(UruStringId::GroupCompressSeparate); break;
        case UruCommandType::GroupCompressSingle: title = GetLocalizedString(UruStringId::GroupCompressSingle); break;
        case UruCommandType::GroupExtractBatch: title = GetLocalizedString(UruStringId::GroupExtractBatch); break;
        case UruCommandType::OpenArchive: title = GetLocalizedString(UruStringId::OpenWithUru); break;
        case UruCommandType::ExtractDialog: title = GetLocalizedString(UruStringId::ExtractFiles); break;
        case UruCommandType::ExtractHere: title = GetLocalizedString(UruStringId::ExtractHere); break;
        case UruCommandType::ExtractSubfolder: title = GetLocalizedString(UruStringId::ExtractFolderPrefix, arcStem); break;
        case UruCommandType::TestArchive: title = GetLocalizedString(UruStringId::TestIntegrity); break;
        case UruCommandType::BatchExtractSeparate: title = GetLocalizedString(UruStringId::BatchExtractSeparate); break;
        case UruCommandType::BatchExtractSeparatePick: title = GetLocalizedString(UruStringId::BatchExtractSeparatePick); break;
        case UruCommandType::BatchExtractMerged: title = GetLocalizedString(UruStringId::BatchExtractMerged); break;
        case UruCommandType::BatchExtractHere: title = GetLocalizedString(UruStringId::BatchExtractHere); break;
        case UruCommandType::BatchTest: title = GetLocalizedString(UruStringId::BatchTest); break;
        case UruCommandType::OpenFolder: title = GetLocalizedString(UruStringId::OpenFolderInUru); break;
        case UruCommandType::AddDialog: title = GetLocalizedString(UruStringId::AddArchive); break;
        case UruCommandType::AddZur: title = GetLocalizedString(UruStringId::AddZurPrefix, addBase); break;
        case UruCommandType::AddZip: title = GetLocalizedString(UruStringId::AddZipPrefix, addBase); break;
        case UruCommandType::BatchAddSeparateZur: title = GetLocalizedString(UruStringId::BatchAddSeparateZur); break;
        case UruCommandType::BatchAddSeparateZip: title = GetLocalizedString(UruStringId::BatchAddSeparateZip); break;
        case UruCommandType::BatchAddSeparate7z: title = GetLocalizedString(UruStringId::BatchAddSeparate7z); break;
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
    GUID g = CLSID_UruShellExt;
    if (m_cmdType != UruCommandType::Root) {
        g.Data1 ^= (0xA5000000u + static_cast<DWORD>(m_cmdType) * 0x101u);
    }
    *pguidCommandName = g;
    return S_OK;
}

IFACEMETHODIMP CUruShellExt::GetState(IShellItemArray* psiItemArray, BOOL fOkToBeSlow, EXPCMDSTATE* pCmdState) {
    if (!pCmdState) return E_POINTER;
    *pCmdState = ECS_ENABLED;

    std::vector<std::wstring> paths = GetPathsFromItemArray(psiItemArray);
    if (!paths.empty()) {
        if (ContainsShortcutPath(paths)) {
            *pCmdState = ECS_HIDDEN;
            return S_OK;
        }
        m_targetPath = paths[0];
        m_targetPaths = paths;
    } else if (!m_targetPath.empty()) {
        std::wstring lower = ToLower(m_targetPath);
        if (EndsWith(lower, L".lnk") || EndsWith(lower, L".url")) {
            *pCmdState = ECS_HIDDEN;
            return S_OK;
        }
    }

    return S_OK;
}

IFACEMETHODIMP CUruShellExt::GetFlags(EXPCMDFLAGS* pFlags) {
    if (!pFlags) return E_POINTER;
    if (m_cmdType == UruCommandType::Root ||
        m_cmdType == UruCommandType::GroupCompressSeparate ||
        m_cmdType == UruCommandType::GroupCompressSingle ||
        m_cmdType == UruCommandType::GroupExtractBatch) {
        *pFlags = ECF_HASSUBCOMMANDS;
    } else {
        *pFlags = ECF_DEFAULT;
    }
    return S_OK;
}

IFACEMETHODIMP CUruShellExt::EnumSubCommands(IEnumExplorerCommand** ppEnum) {
    if (!ppEnum) return E_POINTER;
    *ppEnum = nullptr;

    UruShellSettings cfg = LoadShellSettings();
    if (!cfg.IntegrateShell) {
        *ppEnum = new CUruEnumExplorerCommand({});
        return S_OK;
    }

    std::vector<std::wstring> paths = m_targetPaths;
    if (paths.empty() && !m_targetPath.empty()) {
        paths.push_back(m_targetPath);
    }

    if (m_cmdType == UruCommandType::GroupCompressSeparate) {
        std::vector<CUruShellExt*> sub = {
            new CUruShellExt(UruCommandType::BatchAddSeparateZur, m_targetPath, paths),
            new CUruShellExt(UruCommandType::BatchAddSeparateZip, m_targetPath, paths),
            new CUruShellExt(UruCommandType::BatchAddSeparate7z, m_targetPath, paths),
        };
        *ppEnum = new CUruEnumExplorerCommand(sub);
        return S_OK;
    }

    if (m_cmdType == UruCommandType::GroupCompressSingle) {
        std::vector<CUruShellExt*> sub;
        if (cfg.MenuAddToZur) sub.push_back(new CUruShellExt(UruCommandType::AddZur, m_targetPath, paths));
        if (cfg.MenuAddToZip) sub.push_back(new CUruShellExt(UruCommandType::AddZip, m_targetPath, paths));
        if (cfg.MenuAddToArchive || sub.empty()) sub.push_back(new CUruShellExt(UruCommandType::AddDialog, m_targetPath, paths));
        *ppEnum = new CUruEnumExplorerCommand(sub);
        return S_OK;
    }

    if (m_cmdType == UruCommandType::GroupExtractBatch) {
        std::vector<CUruShellExt*> sub = {
            new CUruShellExt(UruCommandType::BatchExtractSeparate, m_targetPath, paths),
            new CUruShellExt(UruCommandType::BatchExtractSeparatePick, m_targetPath, paths),
            new CUruShellExt(UruCommandType::BatchExtractMerged, m_targetPath, paths),
            new CUruShellExt(UruCommandType::BatchExtractHere, m_targetPath, paths),
        };
        *ppEnum = new CUruEnumExplorerCommand(sub);
        return S_OK;
    }

    if (m_cmdType != UruCommandType::Root) {
        return E_NOTIMPL;
    }

    if (paths.empty() || ContainsShortcutPath(paths)) {
        *ppEnum = new CUruEnumExplorerCommand({});
        return S_OK;
    }

    std::vector<std::wstring> archivePaths;
    std::vector<std::wstring> nonArchivePaths;
    UruSelectionKind kind = ClassifySelection(paths, archivePaths, nonArchivePaths);
    std::vector<CUruShellExt*> subCmds;

    if (kind == UruSelectionKind::SingleArchive) {
        if (cfg.MenuOpenArchive) subCmds.push_back(new CUruShellExt(UruCommandType::OpenArchive, m_targetPath, paths));
        if (cfg.MenuExtractFiles) subCmds.push_back(new CUruShellExt(UruCommandType::ExtractDialog, m_targetPath, paths));
        if (cfg.MenuExtractHere) subCmds.push_back(new CUruShellExt(UruCommandType::ExtractHere, m_targetPath, paths));
        if (cfg.MenuExtractToFolder) subCmds.push_back(new CUruShellExt(UruCommandType::ExtractSubfolder, m_targetPath, paths));
        if (cfg.MenuTestArchive) subCmds.push_back(new CUruShellExt(UruCommandType::TestArchive, m_targetPath, paths));
    } else if (kind == UruSelectionKind::SingleFolderOrFile) {
        if (IsDirectoryPath(paths[0])) {
            subCmds.push_back(new CUruShellExt(UruCommandType::OpenFolder, m_targetPath, paths));
        }
        if (cfg.MenuAddToZur) subCmds.push_back(new CUruShellExt(UruCommandType::AddZur, m_targetPath, paths));
        if (cfg.MenuAddToZip) subCmds.push_back(new CUruShellExt(UruCommandType::AddZip, m_targetPath, paths));
        if (cfg.MenuAddToArchive) subCmds.push_back(new CUruShellExt(UruCommandType::AddDialog, m_targetPath, paths));
    } else if (kind == UruSelectionKind::MultipleArchives) {
        subCmds.push_back(new CUruShellExt(UruCommandType::GroupExtractBatch, m_targetPath, paths));
        if (cfg.MenuTestArchive) subCmds.push_back(new CUruShellExt(UruCommandType::BatchTest, m_targetPath, paths));
    } else if (kind == UruSelectionKind::MultipleFoldersOrFiles) {
        subCmds.push_back(new CUruShellExt(UruCommandType::GroupCompressSeparate, m_targetPath, paths));
        subCmds.push_back(new CUruShellExt(UruCommandType::GroupCompressSingle, m_targetPath, paths));
    } else if (kind == UruSelectionKind::MixedSelection) {
        subCmds.push_back(new CUruShellExt(UruCommandType::GroupCompressSeparate, m_targetPath, paths));
        subCmds.push_back(new CUruShellExt(UruCommandType::GroupCompressSingle, m_targetPath, paths));
        subCmds.push_back(new CUruShellExt(UruCommandType::GroupExtractBatch, m_targetPath, paths));
        if (cfg.MenuTestArchive) subCmds.push_back(new CUruShellExt(UruCommandType::BatchTest, m_targetPath, paths));
    }

    *ppEnum = new CUruEnumExplorerCommand(subCmds);
    return S_OK;
}

IFACEMETHODIMP CUruShellExt::Invoke(IShellItemArray* psiItemArray, IBindCtx* pbc) {
    std::vector<std::wstring> paths = GetPathsFromItemArray(psiItemArray);
    ExecuteCommandAction(m_cmdType, paths);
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

    // 1. Purge legacy static shell\URU keys (we use dynamic COM IContextMenu3 + IExplorerCommand)
    const wchar_t* staleShellTargets[] = {
        L"Software\\Classes\\*\\shell\\URU",
        L"Software\\Classes\\Directory\\shell\\URU",
        L"Software\\Classes\\Folder\\shell\\URU",
        L"Software\\Classes\\Drive\\shell\\URU",
        L"Software\\Classes\\Directory\\Background\\shell\\URU",
        L"Software\\Classes\\AllFilesystemObjects\\shell\\URU",
        L"Software\\Classes\\AllFilesystemObjects\\shellex\\ContextMenuHandlers\\URU"
    };

    HKEY hives[] = { HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE };
    for (HKEY hive : hives) {
        for (const auto* target : staleShellTargets) {
            RegDeleteTreeW(hive, target);
        }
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

    // 3. Register Classic Context Menu Handlers (shellex)
    // Include AllFilesystemObjects so mixed file+folder multi-selections trigger URU cleanly;
    // Initialize()/GetState()/QueryContextMenu() explicitly reject .lnk/.url & virtual items.
    const wchar_t* shellexTargets[] = {
        L"Software\\Classes\\*\\shellex\\ContextMenuHandlers\\UruShellExt",
        L"Software\\Classes\\Directory\\shellex\\ContextMenuHandlers\\UruShellExt",
        L"Software\\Classes\\Folder\\shellex\\ContextMenuHandlers\\UruShellExt",
        L"Software\\Classes\\Drive\\shellex\\ContextMenuHandlers\\UruShellExt",
        L"Software\\Classes\\Directory\\Background\\shellex\\ContextMenuHandlers\\UruShellExt",
        L"Software\\Classes\\AllFilesystemObjects\\shellex\\ContextMenuHandlers\\UruShellExt"
    };

    for (const auto& target : shellexTargets) {
        HKEY hHandlerKey;
        if (RegCreateKeyExW(HKEY_CURRENT_USER, target, 0, nullptr, 0, KEY_WRITE, nullptr, &hHandlerKey, nullptr) == ERROR_SUCCESS) {
            RegSetValueExW(hHandlerKey, nullptr, 0, REG_SZ, (const BYTE*)clsidStr, (DWORD)(wcslen(clsidStr) + 1) * sizeof(wchar_t));
            RegCloseKey(hHandlerKey);
        }
    }

    // 4. Register in Approved Shell Extensions
    HKEY hApproved;
    if (RegCreateKeyExW(HKEY_CURRENT_USER, L"Software\\Microsoft\\Windows\\CurrentVersion\\Shell Extensions\\Approved", 0, nullptr, 0, KEY_WRITE, nullptr, &hApproved, nullptr) == ERROR_SUCCESS) {
        const wchar_t desc[] = L"URU Context Menu Shell Extension";
        RegSetValueExW(hApproved, clsidStr, 0, REG_SZ, (const BYTE*)desc, sizeof(desc));
        RegCloseKey(hApproved);
    }

    // 5. Notify Explorer
    SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, nullptr, nullptr);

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
