#include <windows.h>
#include <wchar.h>

typedef struct com_iface {
    const void *const *vtbl;
    void *owner;
} com_iface;

typedef struct media_player {
    com_iface base;
    com_iface player2;
    com_iface player3;
    com_iface closable;
    LONG refs;
    void *smtc;
} media_player;

typedef HRESULT(WINAPI *ro_get_activation_factory_fn)(void *, const GUID *, void **);
typedef HRESULT(WINAPI *windows_create_string_fn)(const WCHAR *, UINT32, void **);
typedef HRESULT(WINAPI *windows_delete_string_fn)(void *);
typedef const WCHAR *(WINAPI *windows_get_string_raw_buffer_fn)(void *, UINT32 *);
typedef HRESULT(WINAPI *query_interface_fn)(void *, const GUID *, void **);
typedef ULONG(WINAPI *reference_fn)(void *);
typedef HRESULT(WINAPI *get_for_window_fn)(void *, HWND, const GUID *, void **);

static const GUID IID_IINSPECTABLE =
    {0xaf86e2e0, 0xb12d, 0x4c6a, {0x9c, 0x5a, 0xd7, 0xaa, 0x65, 0x10, 0x1e, 0x90}};
static const GUID IID_IUNKNOWN =
    {0x00000000, 0x0000, 0x0000, {0xc0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46}};
static const GUID IID_IACTIVATION_FACTORY =
    {0x00000035, 0x0000, 0x0000, {0xc0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46}};
static const GUID IID_ICLOSABLE =
    {0x30d5a829, 0x7fa4, 0x4026, {0x83, 0xbb, 0xd7, 0x5b, 0xc5, 0x4a, 0x2e, 0x78}};
static const GUID IID_IMEDIA_PLAYER =
    {0x381a83cb, 0x6fff, 0x499b, {0x8d, 0x64, 0x28, 0x85, 0xdf, 0xc1, 0x24, 0x9e}};
static const GUID IID_IMEDIA_PLAYER2 =
    {0x3c841218, 0x2123, 0x4fc5, {0x90, 0x82, 0x2f, 0x88, 0x3f, 0x77, 0xbd, 0xf5}};
static const GUID IID_IMEDIA_PLAYER3 =
    {0xee0660da, 0x031b, 0x4feb, {0xbd, 0x9b, 0x92, 0xe0, 0xa0, 0xa8, 0xd2, 0x99}};
static const GUID IID_COMMAND_MANAGER =
    {0x5acee5a6, 0x5cb6, 0x4a5a, {0x85, 0x21, 0xcc, 0x86, 0xb1, 0xc1, 0xed, 0x37}};
static const GUID IID_SMTC_INTEROP =
    {0xddb0472d, 0xc911, 0x4a1f, {0x86, 0xd9, 0xdc, 0x3d, 0x71, 0xa9, 0x5f, 0x5a}};
static const GUID IID_SMTC =
    {0x99fa3ff4, 0x1742, 0x42a6, {0x90, 0x2e, 0x08, 0x7d, 0x41, 0xf9, 0x65, 0xec}};

static BOOL same_guid(const GUID *left, const GUID *right) {
    return memcmp(left, right, sizeof(GUID)) == 0;
}

static HRESULT WINAPI inspectable_get_iids(void *self, ULONG *count, GUID **iids) {
    UNREFERENCED_PARAMETER(self);
    if (count == NULL || iids == NULL) return E_POINTER;
    *count = 0;
    *iids = NULL;
    return S_OK;
}

static HRESULT WINAPI inspectable_runtime_name(void *self, void **name) {
    UNREFERENCED_PARAMETER(self);
    if (name == NULL) return E_POINTER;
    *name = NULL;
    return S_OK;
}

static HRESULT WINAPI inspectable_trust_level(void *self, int *level) {
    UNREFERENCED_PARAMETER(self);
    if (level == NULL) return E_POINTER;
    *level = 0;
    return S_OK;
}

static HRESULT WINAPI not_implemented(void) {
    return E_NOTIMPL;
}

static HRESULT WINAPI successful_noop(void) {
    return S_OK;
}

static ULONG WINAPI static_add_ref(void *self) {
    UNREFERENCED_PARAMETER(self);
    return 2;
}

static ULONG WINAPI static_release(void *self) {
    UNREFERENCED_PARAMETER(self);
    return 1;
}

static HRESULT WINAPI command_query_interface(void *self, const GUID *iid, void **out) {
    if (out == NULL) return E_POINTER;
    *out = NULL;
    if (same_guid(iid, &IID_IUNKNOWN) || same_guid(iid, &IID_IINSPECTABLE) ||
        same_guid(iid, &IID_COMMAND_MANAGER)) {
        *out = self;
        static_add_ref(self);
        return S_OK;
    }
    return E_NOINTERFACE;
}

static HRESULT WINAPI command_is_enabled(void *self, BOOLEAN *enabled) {
    UNREFERENCED_PARAMETER(self);
    if (enabled == NULL) return E_POINTER;
    *enabled = FALSE;
    return S_OK;
}

static HRESULT WINAPI command_set_enabled(void *self, BOOLEAN enabled) {
    UNREFERENCED_PARAMETER(self);
    UNREFERENCED_PARAMETER(enabled);
    return S_OK;
}

static const void *const command_vtbl[] = {
    command_query_interface, static_add_ref, static_release,
    inspectable_get_iids, inspectable_runtime_name, inspectable_trust_level,
    command_is_enabled, command_set_enabled,
    not_implemented, not_implemented, not_implemented, not_implemented,
    not_implemented, not_implemented, not_implemented, not_implemented,
    not_implemented, not_implemented, not_implemented, not_implemented,
    not_implemented, not_implemented, not_implemented, not_implemented,
    not_implemented, not_implemented, not_implemented, not_implemented,
    not_implemented, not_implemented, not_implemented, not_implemented,
    not_implemented, not_implemented, not_implemented, not_implemented,
    not_implemented, not_implemented
};

static com_iface command_manager = {command_vtbl, NULL};

static ULONG WINAPI player_add_ref(void *self) {
    com_iface *iface = self;
    media_player *player = iface->owner;
    return InterlockedIncrement(&player->refs);
}

static ULONG WINAPI player_release(void *self) {
    com_iface *iface = self;
    media_player *player = iface->owner;
    LONG refs = InterlockedDecrement(&player->refs);
    if (refs == 0) {
        if (player->smtc != NULL) {
            const void *const *vtbl = *(const void *const **)player->smtc;
            ((reference_fn)vtbl[2])(player->smtc);
        }
        HeapFree(GetProcessHeap(), 0, player);
    }
    return refs;
}

static HRESULT WINAPI player_query_interface(void *self, const GUID *iid, void **out) {
    com_iface *iface = self;
    media_player *player = iface->owner;
    if (out == NULL) return E_POINTER;
    *out = NULL;

    if (same_guid(iid, &IID_IUNKNOWN) || same_guid(iid, &IID_IINSPECTABLE) ||
        same_guid(iid, &IID_IMEDIA_PLAYER)) {
        *out = &player->base;
    } else if (same_guid(iid, &IID_IMEDIA_PLAYER2)) {
        *out = &player->player2;
    } else if (same_guid(iid, &IID_IMEDIA_PLAYER3)) {
        *out = &player->player3;
    } else if (same_guid(iid, &IID_ICLOSABLE)) {
        *out = &player->closable;
    } else {
        return E_NOINTERFACE;
    }

    player_add_ref(*out);
    return S_OK;
}

static HRESULT get_smtc(media_player *player) {
    static const WCHAR smtc_name[] = L"Windows.Media.SystemMediaTransportControls";
    HMODULE combase = GetModuleHandleW(L"combase.dll");
    windows_create_string_fn create_string;
    windows_delete_string_fn delete_string;
    ro_get_activation_factory_fn get_activation_factory;
    void *name = NULL;
    void *factory = NULL;
    void *interop = NULL;
    HRESULT hr;

    if (player->smtc != NULL) return S_OK;
    if (combase == NULL) combase = LoadLibraryW(L"combase.dll");
    if (combase == NULL) return HRESULT_FROM_WIN32(GetLastError());

    create_string = (windows_create_string_fn)GetProcAddress(combase, "WindowsCreateString");
    delete_string = (windows_delete_string_fn)GetProcAddress(combase, "WindowsDeleteString");
    get_activation_factory =
        (ro_get_activation_factory_fn)GetProcAddress(combase, "RoGetActivationFactory");
    if (create_string == NULL || delete_string == NULL || get_activation_factory == NULL) {
        return E_NOINTERFACE;
    }

    hr = create_string(smtc_name, ARRAYSIZE(smtc_name) - 1, &name);
    if (FAILED(hr)) return hr;
    hr = get_activation_factory(name, &IID_IACTIVATION_FACTORY, &factory);
    delete_string(name);
    if (FAILED(hr)) return hr;

    hr = ((query_interface_fn)(*(const void *const *const *)factory)[0])(
        factory, &IID_SMTC_INTEROP, &interop);
    ((reference_fn)(*(const void *const *const *)factory)[2])(factory);
    if (FAILED(hr)) return hr;

    hr = ((get_for_window_fn)(*(const void *const *const *)interop)[6])(
        interop, NULL, &IID_SMTC, &player->smtc);
    ((reference_fn)(*(const void *const *const *)interop)[2])(interop);
    return hr;
}

static HRESULT WINAPI player_get_smtc(void *self, void **out) {
    com_iface *iface = self;
    media_player *player = iface->owner;
    HRESULT hr;
    if (out == NULL) return E_POINTER;
    *out = NULL;
    hr = get_smtc(player);
    if (FAILED(hr)) return hr;
    ((reference_fn)(*(const void *const *const *)player->smtc)[1])(player->smtc);
    *out = player->smtc;
    return S_OK;
}

static HRESULT WINAPI player_get_command_manager(void *self, void **out) {
    UNREFERENCED_PARAMETER(self);
    if (out == NULL) return E_POINTER;
    *out = &command_manager;
    static_add_ref(&command_manager);
    return S_OK;
}

static const void *const media_player_vtbl[] = {
    player_query_interface, player_add_ref, player_release,
    inspectable_get_iids, inspectable_runtime_name, inspectable_trust_level,
    not_implemented, not_implemented, not_implemented, not_implemented,
    not_implemented, not_implemented, not_implemented, not_implemented,
    not_implemented, not_implemented, not_implemented, not_implemented,
    not_implemented, not_implemented, not_implemented, not_implemented,
    not_implemented, not_implemented, not_implemented, not_implemented,
    not_implemented, not_implemented, not_implemented, not_implemented,
    not_implemented, not_implemented, not_implemented, not_implemented,
    not_implemented, not_implemented, not_implemented, not_implemented,
    not_implemented, not_implemented, successful_noop, successful_noop,
    not_implemented
};

static const void *const media_player2_vtbl[] = {
    player_query_interface, player_add_ref, player_release,
    inspectable_get_iids, inspectable_runtime_name, inspectable_trust_level,
    player_get_smtc, not_implemented, not_implemented, not_implemented, not_implemented
};

static const void *const media_player3_vtbl[] = {
    player_query_interface, player_add_ref, player_release,
    inspectable_get_iids, inspectable_runtime_name, inspectable_trust_level,
    not_implemented, not_implemented, not_implemented, not_implemented,
    not_implemented, not_implemented, not_implemented, not_implemented,
    not_implemented, not_implemented, not_implemented, player_get_command_manager,
    not_implemented, not_implemented, not_implemented, not_implemented,
    not_implemented, not_implemented, not_implemented, not_implemented,
    not_implemented
};

static const void *const closable_vtbl[] = {
    player_query_interface, player_add_ref, player_release,
    inspectable_get_iids, inspectable_runtime_name, inspectable_trust_level,
    successful_noop
};

static HRESULT WINAPI activate_media_player(void *self, void **out) {
    media_player *player;
    UNREFERENCED_PARAMETER(self);
    if (out == NULL) return E_POINTER;
    *out = NULL;

    player = HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, sizeof(*player));
    if (player == NULL) return E_OUTOFMEMORY;
    player->base.vtbl = media_player_vtbl;
    player->player2.vtbl = media_player2_vtbl;
    player->player3.vtbl = media_player3_vtbl;
    player->closable.vtbl = closable_vtbl;
    player->base.owner = player;
    player->player2.owner = player;
    player->player3.owner = player;
    player->closable.owner = player;
    player->refs = 1;
    *out = &player->base;
    return S_OK;
}

static HRESULT WINAPI factory_query_interface(void *self, const GUID *iid, void **out) {
    if (out == NULL) return E_POINTER;
    *out = NULL;
    if (same_guid(iid, &IID_IUNKNOWN) || same_guid(iid, &IID_IINSPECTABLE) ||
        same_guid(iid, &IID_IACTIVATION_FACTORY)) {
        *out = self;
        static_add_ref(self);
        return S_OK;
    }
    return E_NOINTERFACE;
}

static const void *const factory_vtbl[] = {
    factory_query_interface, static_add_ref, static_release,
    inspectable_get_iids, inspectable_runtime_name, inspectable_trust_level,
    activate_media_player
};

static com_iface activation_factory = {factory_vtbl, NULL};

static BOOL requested_class_is_media_player(void *classid) {
    static const WCHAR class_name[] = L"Windows.Media.Playback.MediaPlayer";
    HMODULE combase = GetModuleHandleW(L"combase.dll");
    windows_get_string_raw_buffer_fn raw_buffer;
    const WCHAR *value;
    UINT32 length = 0;

    if (combase == NULL) return FALSE;
    raw_buffer =
        (windows_get_string_raw_buffer_fn)GetProcAddress(combase, "WindowsGetStringRawBuffer");
    if (raw_buffer == NULL) return FALSE;
    value = raw_buffer(classid, &length);
    return value != NULL && length == ARRAYSIZE(class_name) - 1 &&
           wcsncmp(value, class_name, length) == 0;
}

__declspec(dllexport) HRESULT WINAPI DllGetActivationFactory(void *classid, void **out) {
    if (out == NULL) return E_POINTER;
    *out = NULL;
    if (!requested_class_is_media_player(classid)) return CLASS_E_CLASSNOTAVAILABLE;
    *out = &activation_factory;
    static_add_ref(&activation_factory);
    return S_OK;
}

__declspec(dllexport) HRESULT WINAPI DllGetClassObject(
    const GUID *classid, const GUID *iid, void **out) {
    UNREFERENCED_PARAMETER(classid);
    UNREFERENCED_PARAMETER(iid);
    if (out != NULL) *out = NULL;
    return CLASS_E_CLASSNOTAVAILABLE;
}
