// launch OUT PROG ARGS...: runs PROG and writes "wall_us user_us sys_us maxrss_kb status" to OUT. A small parent, because Linux hands the parent's peak to the child.
#define _GNU_SOURCE
#include <stdio.h>
#include <stdlib.h>
#include <sys/resource.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>
int main(int c, char **v) {
  struct timespec a, b; struct rusage r; int st;
  clock_gettime(CLOCK_MONOTONIC, &a);
  pid_t p = fork(); if (!p) { execvp(v[2], v + 2); _exit(127); }
  wait4(p, &st, 0, &r); clock_gettime(CLOCK_MONOTONIC, &b);
  FILE *f = fopen(v[1], "w");
  fprintf(f, "%ld %ld %ld %ld %d\n", (b.tv_sec - a.tv_sec) * 1000000L + (b.tv_nsec - a.tv_nsec) / 1000, r.ru_utime.tv_sec * 1000000L + r.ru_utime.tv_usec,
    r.ru_stime.tv_sec * 1000000L + r.ru_stime.tv_usec, r.ru_maxrss, WIFEXITED(st) ? WEXITSTATUS(st) : 256 + WTERMSIG(st));
  return 0;
}
