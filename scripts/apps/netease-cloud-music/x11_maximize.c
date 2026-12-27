#define _GNU_SOURCE
#include <X11/Xatom.h>
#include <X11/Xlib.h>
#include <X11/Xutil.h>
#include <dlfcn.h>
#include <pthread.h>
#include <strings.h>

/* Wine loads winex11.drv locally, so its Xlib need not be in RTLD_NEXT.
 * Use the already loaded Xlib and avoid adding a dependency to non-X11 children. */
static pthread_once_t once = PTHREAD_ONCE_INIT;
static __typeof__(XGetWindowProperty) *get_property;
static __typeof__(XInternAtom) *intern_atom;
static __typeof__(XGetClassHint) *get_class;
static __typeof__(XFree) *xfree;

static void resolve_xlib(void)
{
    void *lib = dlopen("libX11.so.6", RTLD_LAZY | RTLD_NOLOAD);

    get_property = dlsym(RTLD_NEXT, "XGetWindowProperty");
    if (!lib) return;
    if (!get_property) get_property = dlsym(lib, "XGetWindowProperty");
    intern_atom = dlsym(lib, "XInternAtom");
    get_class = dlsym(lib, "XGetClassHint");
    xfree = dlsym(lib, "XFree");
}

static Bool is_cloudmusic(Display *display, Window window)
{
    XClassHint hint = {0};
    if (!get_class(display, window, &hint)) return False;
    Bool match = hint.res_class && !strcasecmp(hint.res_class, "cloudmusic.exe");
    xfree(hint.res_name);
    xfree(hint.res_class);
    return match;
}

/* The compositor already sends the correct geometry via ConfigureNotify.
 * Wine 11 also turns both maximize atoms into SC_MAXIMIZE, which can size
 * the borderless player to the whole monitor instead of that geometry.
 * Filter only the local reply, never the window property on the X server. */
static void filter_maximize_state(Display *display, Window window, Atom *states, unsigned long *count)
{
    Atom horizontal = intern_atom(display, "_NET_WM_STATE_MAXIMIZED_HORZ", True);
    Atom vertical = intern_atom(display, "_NET_WM_STATE_MAXIMIZED_VERT", True);
    if (horizontal == None || vertical == None) return;

    Bool has_horizontal = False, has_vertical = False;
    for (unsigned long i = 0; i < *count; i++) {
        if (states[i] == horizontal) has_horizontal = True;
        if (states[i] == vertical) has_vertical = True;
    }
    if (!has_horizontal || !has_vertical || !is_cloudmusic(display, window)) return;

    unsigned long kept = 0;
    for (unsigned long i = 0; i < *count; i++) {
        if (states[i] != horizontal && states[i] != vertical) states[kept++] = states[i];
    }
    *count = kept;
    states[kept] = None; /* Keep Xlib's trailing zero after shortening the reply. */
}

int XGetWindowProperty(Display *display, Window window, Atom property, long offset,
                       long length, Bool remove, Atom requested_type, Atom *type,
                       int *format, unsigned long *count, unsigned long *remaining,
                       unsigned char **value)
{
    pthread_once(&once, resolve_xlib);
    if (!get_property) return BadImplementation;
    int result = get_property(display, window, property, offset, length, remove,
                              requested_type, type, format, count, remaining, value);
    if (result != Success || remove || offset || requested_type != XA_ATOM) return result;
    if (*type != XA_ATOM || *format != 32 || *remaining || *count < 2 || !*value) return result;

    if (intern_atom && get_class && xfree && property == intern_atom(display, "_NET_WM_STATE", True))
        filter_maximize_state(display, window, (Atom *)*value, count);
    return result;
}
