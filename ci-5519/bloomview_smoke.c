// GTK4 stand-in for Perry UI's BloomView, driving bloom_attach_native from
// libbloom_linux.a without Perry. Layout of the 640x480 window:
//   - a green header (#00ff00, 60 px; 160 px after SIGUSR1)
//   - the "BloomView": a focusable widget the engine attaches to and clears
//     to magenta (#ff00ff) every frame
//   - a blue footer (#0000ff, 60 px)
// stdout protocol (one line each, flushed):
//   ATTACHED <scale>                 after bloom_attach_native returned 1.0
//   READY <frame> <x> <y> <w> <h>    BloomView bounds in window coords, after
//                                    30 frames and after each relayout
//   INPUT key_a=<0|1> btn0=<0|1> mouse=<x>,<y> wheel=<w>   when it changes
//   CLOSED should_close=<0|1>        after the window is destroyed
// SIGUSR1 grows the header (moves + shrinks the view), SIGUSR2 calls the
// window FFIs that must be no-ops while attached, SIGTERM closes the window.
#include <gtk/gtk.h>
#include <glib-unix.h>
#ifdef GDK_WINDOWING_X11
#include <gdk/x11/gdkx.h>
#endif
#include <stdint.h>
#include <signal.h>
#include <stdio.h>
#include <string.h>

double bloom_attach_native(int64_t handle, double w, double h);
void bloom_begin_drawing(void);
void bloom_end_drawing(void);
void bloom_clear_background(double r, double g, double b, double a);
double bloom_window_should_close(void);
double bloom_is_key_down(double key);
double bloom_is_mouse_button_down(double button);
double bloom_is_mouse_button_pressed(double button);
double bloom_get_mouse_x(void);
double bloom_get_mouse_y(void);
double bloom_get_mouse_wheel(void);
void bloom_toggle_fullscreen(void);
void bloom_disable_cursor(void);
void bloom_enable_cursor(void);

// The engine calls into Perry's geisterhand; no Perry here.
void perry_geisterhand_pump(void) {}
void perry_geisterhand_register_screenshot_capture(void *f) { (void)f; }

static GtkWidget *window, *header, *view;
static int attached, frames, ready_at = 30;
static char last_input[160];
static int seen_key_a, seen_btn0;
static double min_wheel;

// X11 only: depth of the toplevel and of its children (the engine's child
// among them), for diagnosing presentation problems.
static void report_x11_depths(GtkWidget *w) {
#ifdef GDK_WINDOWING_X11
  GdkSurface *surf = gtk_native_get_surface(gtk_widget_get_native(w));
  if (!GDK_IS_X11_SURFACE(surf)) return;
  Display *d = gdk_x11_display_get_xdisplay(gdk_surface_get_display(surf));
  Window top = gdk_x11_surface_get_xid(surf), root, parent, *kids = NULL;
  unsigned n = 0;
  XWindowAttributes a;
  XGetWindowAttributes(d, top, &a);
  printf("X11 toplevel depth=%d visual=0x%lx\n", a.depth, XVisualIDFromVisual(a.visual));
  if (XQueryTree(d, top, &root, &parent, &kids, &n)) {
    for (unsigned i = 0; i < n; i++) {
      XGetWindowAttributes(d, kids[i], &a);
      printf("X11 child depth=%d visual=0x%lx %dx%d\n", a.depth,
             XVisualIDFromVisual(a.visual), a.width, a.height);
    }
    if (kids) XFree(kids);
  }
  fflush(stdout);
#else
  (void)w;
#endif
}

static void report_bounds(void) {
  graphene_rect_t b;
  if (!gtk_widget_compute_bounds(view, window, &b)) return;
  printf("READY %d %.0f %.0f %.0f %.0f\n", frames, b.origin.x, b.origin.y,
         b.size.width, b.size.height);
  fflush(stdout);
}

static gboolean tick(GtkWidget *w, GdkFrameClock *clock, gpointer data) {
  (void)clock; (void)data;
  if (!attached) {
    if (bloom_attach_native((int64_t)(intptr_t)w, 320, 240) != 1.0)
      return G_SOURCE_CONTINUE;  // not mapped yet; retry next frame
    attached = 1;
    // Keyboard input goes to the focused widget; Perry's BloomView is
    // focusable the same way. (A click also grabs focus: see gtk_host.)
    gtk_widget_grab_focus(w);
    printf("ATTACHED %d\n", gtk_widget_get_scale_factor(w));
    fflush(stdout);
  }
  bloom_begin_drawing();
  // Sample input between begin and end, as a game does. key_a/btn0 are sticky
  // (seen down at least once) and wheel keeps the most negative value, so a
  // short press between two samples is not lost.
  if (bloom_is_key_down(65)) seen_key_a = 1;
  if (bloom_is_mouse_button_down(0) || bloom_is_mouse_button_pressed(0)) seen_btn0 = 1;
  double wh = bloom_get_mouse_wheel();
  if (wh < min_wheel) min_wheel = wh;
  double mx = bloom_get_mouse_x(), my = bloom_get_mouse_y();
  bloom_clear_background(255, 0, 255, 255);
  bloom_end_drawing();
  frames++;
  if (frames == ready_at) report_bounds();
  if (frames == 30) report_x11_depths(w);
  char line[160];
  snprintf(line, sizeof line, "INPUT key_a=%d btn0=%d mouse=%.0f,%.0f wheel=%.1f",
           seen_key_a, seen_btn0, mx, my, min_wheel);
  if (strcmp(line, last_input) != 0) {
    strcpy(last_input, line);
    puts(line);
    fflush(stdout);
  }
  return G_SOURCE_CONTINUE;
}

static gboolean on_usr1(gpointer data) {
  (void)data;
  gtk_widget_set_size_request(header, -1, 160);
  ready_at = frames + 30;
  return G_SOURCE_CONTINUE;
}

static gboolean on_usr2(gpointer data) {
  (void)data;
  bloom_toggle_fullscreen();
  bloom_disable_cursor();
  bloom_enable_cursor();
  puts("WINDOW_FFI_OK");
  fflush(stdout);
  return G_SOURCE_CONTINUE;
}

static gboolean on_term(gpointer data) {
  (void)data;
  gtk_window_destroy(GTK_WINDOW(window));
  return G_SOURCE_REMOVE;
}

// Diagnostics only: what GTK itself delivers to the window, so a missing
// engine INPUT line can be told apart from an event GTK never got.
static gboolean diag_scroll(GtkEventControllerScroll *c, double dx, double dy, gpointer d) {
  (void)c; (void)d;
  printf("GTK scroll dx=%.1f dy=%.1f\n", dx, dy);
  fflush(stdout);
  return FALSE;
}
static void diag_press(GtkGestureClick *g, int n, double x, double y, gpointer d) {
  (void)n; (void)d;
  printf("GTK press button=%u x=%.0f y=%.0f\n",
         gtk_gesture_single_get_current_button(GTK_GESTURE_SINGLE(g)), x, y);
  fflush(stdout);
}
static gboolean diag_key(GtkEventControllerKey *c, guint keyval, guint code, GdkModifierType st, gpointer d) {
  (void)c; (void)code; (void)st; (void)d;
  printf("GTK key keyval=0x%x\n", keyval);
  fflush(stdout);
  return FALSE;
}

static GtkWidget *band(const char *css_class, int height) {
  GtkWidget *b = gtk_label_new(css_class);
  gtk_widget_add_css_class(b, css_class);
  gtk_widget_set_size_request(b, -1, height);
  return b;
}

static void on_destroy(GtkWidget *w, gpointer app) {
  (void)w;
  // One more frame after the widget unrealized: begin_drawing sees the host
  // gone, end_drawing must not render (and must not crash).
  if (attached) {
    bloom_begin_drawing();
    bloom_end_drawing();
  }
  printf("CLOSED should_close=%d\n", (int)bloom_window_should_close());
  fflush(stdout);
  g_application_quit(G_APPLICATION(app));
}

static void activate(GtkApplication *app, gpointer data) {
  (void)data;
  GtkCssProvider *css = gtk_css_provider_new();
  const char *rules =
      ".green { background: #00ff00; color: #00ff00; }"
      ".blue { background: #0000ff; color: #0000ff; }"
      "window { background: #808080; }";
#if GTK_CHECK_VERSION(4, 12, 0)
  gtk_css_provider_load_from_string(css, rules);
#else
  gtk_css_provider_load_from_data(css, rules, -1);  // GTK 4.6 (Ubuntu 22.04)
#endif
  gtk_style_context_add_provider_for_display(gdk_display_get_default(),
      GTK_STYLE_PROVIDER(css), GTK_STYLE_PROVIDER_PRIORITY_APPLICATION);

  window = gtk_application_window_new(app);
  gtk_window_set_default_size(GTK_WINDOW(window), 640, 480);
  // SMOKE_DECORATED=1 keeps GTK's client-side decorations (header bar and,
  // under a compositor, a shadow), which offsets the view inside the surface.
  const char *deco = g_getenv("SMOKE_DECORATED");
  gtk_window_set_decorated(GTK_WINDOW(window), deco && deco[0] == '1');
  GtkWidget *box = gtk_box_new(GTK_ORIENTATION_VERTICAL, 0);
  header = band("green", 60);
  view = gtk_drawing_area_new();
  gtk_widget_set_vexpand(view, TRUE);
  gtk_widget_set_hexpand(view, TRUE);
  gtk_widget_set_focusable(view, TRUE);
  gtk_box_append(GTK_BOX(box), header);
  gtk_box_append(GTK_BOX(box), view);
  gtk_box_append(GTK_BOX(box), band("blue", 60));
  gtk_window_set_child(GTK_WINDOW(window), box);
  gtk_widget_add_tick_callback(view, tick, NULL, NULL);
  GtkEventController *ds = gtk_event_controller_scroll_new(GTK_EVENT_CONTROLLER_SCROLL_BOTH_AXES);
  gtk_event_controller_set_propagation_phase(ds, GTK_PHASE_CAPTURE);
  g_signal_connect(ds, "scroll", G_CALLBACK(diag_scroll), NULL);
  gtk_widget_add_controller(window, ds);
  GtkGesture *dp = gtk_gesture_click_new();
  gtk_gesture_single_set_button(GTK_GESTURE_SINGLE(dp), 0);
  gtk_event_controller_set_propagation_phase(GTK_EVENT_CONTROLLER(dp), GTK_PHASE_CAPTURE);
  g_signal_connect(dp, "pressed", G_CALLBACK(diag_press), NULL);
  gtk_widget_add_controller(window, GTK_EVENT_CONTROLLER(dp));
  GtkEventController *dk = gtk_event_controller_key_new();
  gtk_event_controller_set_propagation_phase(dk, GTK_PHASE_CAPTURE);
  g_signal_connect(dk, "key-pressed", G_CALLBACK(diag_key), NULL);
  gtk_widget_add_controller(window, dk);
  g_signal_connect(window, "destroy", G_CALLBACK(on_destroy), app);
  g_unix_signal_add(SIGUSR1, on_usr1, NULL);
  g_unix_signal_add(SIGUSR2, on_usr2, NULL);
  g_unix_signal_add(SIGTERM, on_term, NULL);
  gtk_window_present(GTK_WINDOW(window));
}

int main(int argc, char **argv) {
  GtkApplication *app = gtk_application_new("dev.bloom.BloomViewSmoke",
                                            G_APPLICATION_NON_UNIQUE);
  g_signal_connect(app, "activate", G_CALLBACK(activate), NULL);
  int rc = g_application_run(G_APPLICATION(app), argc, argv);
  g_object_unref(app);
  return rc;
}
