// macOS: counts the system calls of a process that a server makes per request; SIGUSR2 prints and clears them.
#include <signal.h>
#include <stdio.h>
#include <sys/event.h>
#include <sys/socket.h>
#include <sys/uio.h>
#include <time.h>
#include <unistd.h>
#define LIST X(read) X(send) X(sendmsg) X(writev) X(poll_zero) X(poll_zero_empty) X(poll_wait) X(kevent64)
enum {
#define X(n) C_##n,
LIST
#undef X
N };
static const char *names[] = {
#define X(n) #n,
LIST
#undef X
};
static _Atomic long c[N];
#define IP(n) __attribute__((used, section("__DATA,__interpose"))) static struct { const void *a, *b; } i_##n = {(void *)my_##n, (void *)n}
static ssize_t my_read(int f, void *b, size_t n) { c[C_read]++; return read(f, b, n); } IP(read);
static ssize_t my_send(int f, const void *b, size_t n, int g) { c[C_send]++; return send(f, b, n, g); } IP(send);
static ssize_t my_sendmsg(int f, const struct msghdr *m, int g) { c[C_sendmsg]++; return sendmsg(f, m, g); } IP(sendmsg);
static ssize_t my_writev(int f, const struct iovec *v, int n) { c[C_writev]++; return writev(f, v, n); } IP(writev);
static void polled(int zero, int r) { if (!zero) c[C_poll_wait]++; else { c[C_poll_zero]++; if (r == 0) c[C_poll_zero_empty]++; } }
static int my_kevent(int k, const struct kevent *a, int n, struct kevent *b, int m, const struct timespec *t) { int r = kevent(k, a, n, b, m, t); if (m > 0) polled(t && !t->tv_sec && !t->tv_nsec, r); return r; } IP(kevent);
static int my_kevent64(int k, const struct kevent64_s *a, int n, struct kevent64_s *b, int m, unsigned f, const struct timespec *t) { int r = kevent64(k, a, n, b, m, f, t); c[C_kevent64]++; if (m > 0) polled((f & 1) || (t && !t->tv_sec && !t->tv_nsec), r); return r; } IP(kevent64);
static void show(int s) { char b[1024]; int n = snprintf(b, sizeof b, "CALLS"); for (int i = 0; i < N; i++) n += snprintf(b + n, sizeof b - n, " %s=%ld", names[i], (long)c[i]), c[i] = 0; b[n++] = '\n'; (void)!write(2, b, n); }
__attribute__((constructor)) static void init(void) { signal(SIGUSR2, show); }
