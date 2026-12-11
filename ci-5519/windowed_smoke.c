// Control case: the engine's own windowed X11 path (bloom_init_window), no
// GTK. If this view is not magenta either, presentation itself is broken in
// the environment, not the GTK attach. Prints READY after 30 frames and runs
// until SIGTERM.
#include <signal.h>
#include <stdio.h>
#include <stdint.h>

void bloom_init_window(double w, double h, const unsigned char *title, double fullscreen);
void bloom_begin_drawing(void);
void bloom_end_drawing(void);
void bloom_clear_background(double r, double g, double b, double a);
void perry_geisterhand_pump(void) {}
void perry_geisterhand_register_screenshot_capture(void *f) { (void)f; }

static volatile sig_atomic_t stop;
static void on_term(int s) { (void)s; stop = 1; }

int main(void) {
  signal(SIGTERM, on_term);
  bloom_init_window(640, 480, NULL, 0);
  for (int f = 1; !stop; f++) {
    bloom_begin_drawing();
    bloom_clear_background(255, 0, 255, 255);
    bloom_end_drawing();
    if (f == 30) { puts("READY"); fflush(stdout); }
  }
  puts("CLOSED");
  return 0;
}
