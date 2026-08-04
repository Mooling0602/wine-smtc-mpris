#include <windows.h>
#include <stdio.h>

typedef HRESULT(WINAPI *create_smtc_fn)(void **control);
typedef void(WINAPI *destroy_smtc_fn)(void *control);

int wmain(void) {
    const wchar_t *library_path =
        L"C:\\Program Files\\NetEase\\CloudMusic\\winrt_utils.dll";
    HMODULE library = LoadLibraryW(library_path);
    if (library == NULL) {
        fprintf(stderr, "LoadLibraryW failed: %lu\n", GetLastError());
        return 1;
    }

    create_smtc_fn create = (create_smtc_fn)GetProcAddress(library, "WinRTUtilsSMTCCreate");
    destroy_smtc_fn destroy = (destroy_smtc_fn)GetProcAddress(library, "WinRTUtilsSMTCDestroy");
    if (create == NULL || destroy == NULL) {
        fprintf(stderr, "NetEase SMTC exports are unavailable\n");
        return 2;
    }

    void *control = NULL;
    HRESULT result = create(&control);
    printf("WinRTUtilsSMTCCreate returned 0x%08lx, control=%p\n", result, control);
    if (SUCCEEDED(result) && control != NULL) {
        destroy(control);
    }

    return FAILED(result) ? 3 : 0;
}
