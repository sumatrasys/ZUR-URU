/*
 * SPDX-License-Identifier: GPL-3.0-or-later
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * Sumatra Singularity (https://github.com/sumatrasys)
 *
 * URU Windows Shell Extension
 * Implements IShellExtInit, IContextMenu3, IContextMenu2, IContextMenu, and IExplorerCommand
 */

#pragma once

#ifndef WIN32_LEAN_AND_MEAN
#define WIN32_LEAN_AND_MEAN
#endif

#include <windows.h>
#include <shobjidl_core.h>
#include <shobjidl.h>
#include <shlobj.h>
#include <shellapi.h>
#include <shlwapi.h>
#include <string>
#include <vector>
#include <map>

// Unique CLSID for URU Explorer Command & Shell Extension: {C57E88F0-24B6-4E87-9B3B-094DE70C15F6}
inline const CLSID CLSID_UruShellExt = 
    { 0xc57e88f0, 0x24b6, 0x4e87, { 0x9b, 0x3b, 0x09, 0x4d, 0xe7, 0x0c, 0x15, 0xf6 } };

enum class UruSelectionKind {
    None,
    SingleArchive,
    SingleFolderOrFile,
    MultipleArchives,
    MultipleFoldersOrFiles,
    MixedSelection
};

enum class UruCommandType {
    Root,
    // Submenu group nodes (Windows 11 IExplorerCommand cascades)
    GroupCompressSeparate,
    GroupCompressSingle,
    GroupExtractBatch,
    // Single archive actions
    OpenArchive,
    ExtractDialog,
    ExtractHere,
    ExtractSubfolder,
    TestArchive,
    // Batch archive extraction & verification
    BatchExtractSeparate,
    BatchExtractSeparatePick,
    BatchExtractMerged,
    BatchExtractHere,
    BatchTest,
    // Single & merged compression actions
    OpenFolder,
    AddDialog,
    AddZur,
    AddZip,
    // Batch per-item compression actions
    BatchAddSeparateZur,
    BatchAddSeparateZip,
    BatchAddSeparate7z
};

class CUruShellExt : public IShellExtInit, public IContextMenu3, public IExplorerCommand {
public:
    CUruShellExt(UruCommandType cmdType = UruCommandType::Root,
                 const std::wstring& targetPath = L"",
                 const std::vector<std::wstring>& targetPaths = {});
    virtual ~CUruShellExt();

    // IUnknown
    IFACEMETHODIMP QueryInterface(REFIID riid, void** ppv) override;
    IFACEMETHODIMP_(ULONG) AddRef() override;
    IFACEMETHODIMP_(ULONG) Release() override;

    // IShellExtInit
    IFACEMETHODIMP Initialize(PCIDLIST_ABSOLUTE pidlFolder, IDataObject* pdtobj, HKEY hkeyProgID) override;

    // IContextMenu
    IFACEMETHODIMP QueryContextMenu(HMENU hmenu, UINT indexMenu, UINT idCmdFirst, UINT idCmdLast, UINT uFlags) override;
    IFACEMETHODIMP InvokeCommand(LPCMINVOKECOMMANDINFO pici) override;
    IFACEMETHODIMP GetCommandString(UINT_PTR idCmd, UINT uType, UINT* pReserved, LPSTR pszName, UINT cchMax) override;

    // IContextMenu2
    IFACEMETHODIMP HandleMenuMsg(UINT uMsg, WPARAM wParam, LPARAM lParam) override;

    // IContextMenu3
    IFACEMETHODIMP HandleMenuMsg2(UINT uMsg, WPARAM wParam, LPARAM lParam, LRESULT* plResult) override;

    // IExplorerCommand
    IFACEMETHODIMP GetTitle(IShellItemArray* psiItemArray, LPWSTR* ppszName) override;
    IFACEMETHODIMP GetIcon(IShellItemArray* psiItemArray, LPWSTR* ppszIcon) override;
    IFACEMETHODIMP GetToolTip(IShellItemArray* psiItemArray, LPWSTR* ppszToolTip) override;
    IFACEMETHODIMP GetCanonicalName(GUID* pguidCommandName) override;
    IFACEMETHODIMP GetState(IShellItemArray* psiItemArray, BOOL fOkToBeSlow, EXPCMDSTATE* pCmdState) override;
    IFACEMETHODIMP Invoke(IShellItemArray* psiItemArray, IBindCtx* pbc) override;
    IFACEMETHODIMP GetFlags(EXPCMDFLAGS* pFlags) override;
    IFACEMETHODIMP EnumSubCommands(IEnumExplorerCommand** ppEnum) override;

private:
    long m_refCount;
    UruCommandType m_cmdType;
    std::wstring m_targetPath;
    std::vector<std::wstring> m_targetPaths;
    HBITMAP m_hMenuBmp;
    std::map<UINT, UruCommandType> m_addedCmdMap;

    void InitIconBitmap();
    std::vector<std::wstring> GetPathsFromItemArray(IShellItemArray* psiItemArray);
    static bool IsArchiveFile(const std::wstring& path);
    static bool IsDirectoryPath(const std::wstring& path);
    static UruSelectionKind ClassifySelection(const std::vector<std::wstring>& paths,
                                              std::vector<std::wstring>& archivePaths,
                                              std::vector<std::wstring>& nonArchivePaths);
    static std::wstring GetCleanArchiveStem(const std::wstring& path);
    static std::wstring GetItemArchiveBaseName(const std::wstring& path);
    static std::wstring GetParentFolderBaseName(const std::wstring& path);
    static std::wstring WriteBatchListTempFile(const std::vector<std::wstring>& paths);
    void ExecuteCommandAction(UruCommandType action, const std::vector<std::wstring>& rawPaths);
    void LaunchProcess(const std::wstring& appPath, const std::wstring& arguments, const std::wstring& workDir, bool silent = false);
};

class CUruEnumExplorerCommand : public IEnumExplorerCommand {
public:
    CUruEnumExplorerCommand(const std::vector<CUruShellExt*>& commands);
    virtual ~CUruEnumExplorerCommand();

    // IUnknown
    IFACEMETHODIMP QueryInterface(REFIID riid, void** ppv) override;
    IFACEMETHODIMP_(ULONG) AddRef() override;
    IFACEMETHODIMP_(ULONG) Release() override;

    // IEnumExplorerCommand
    IFACEMETHODIMP Next(ULONG celt, IExplorerCommand** pUICommand, ULONG* pceltFetched) override;
    IFACEMETHODIMP Skip(ULONG celt) override;
    IFACEMETHODIMP Reset() override;
    IFACEMETHODIMP Clone(IEnumExplorerCommand** ppEnum) override;

private:
    long m_refCount;
    ULONG m_index;
    std::vector<CUruShellExt*> m_commands;
};

class CUruClassFactory : public IClassFactory {
public:
    CUruClassFactory();
    virtual ~CUruClassFactory();

    // IUnknown
    IFACEMETHODIMP QueryInterface(REFIID riid, void** ppv) override;
    IFACEMETHODIMP_(ULONG) AddRef() override;
    IFACEMETHODIMP_(ULONG) Release() override;

    // IClassFactory
    IFACEMETHODIMP CreateInstance(IUnknown* pUnkOuter, REFIID riid, void** ppv) override;
    IFACEMETHODIMP LockServer(BOOL fLock) override;

private:
    long m_refCount;
};
