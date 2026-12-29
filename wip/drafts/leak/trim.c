// once a minute: how much is in use, how much the program holds, then what is not needed goes back to the system, and how much it holds after that
#define _GNU_SOURCE
#include <malloc.h>
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <unistd.h>
static long rss(void) { FILE *f = fopen("/proc/self/statm", "r"); long a = 0, b = 0; if (f) { if (fscanf(f, "%ld %ld", &a, &b) != 2) b = 0; fclose(f); } return b * 4096 / 1048576; }
static void *run(void *x) {
    const char *o = getenv("TRIM_LOG"); int quiet = getenv("TRIM_ONLY_LOOK") != NULL;
    for (int i = 0;; i++) {
        sleep(30);
        struct mallinfo2 m = mallinfo2(); long before = rss(); struct timespec a, b; clock_gettime(CLOCK_MONOTONIC, &a);
        if (!quiet) malloc_trim(0);
        clock_gettime(CLOCK_MONOTONIC, &b);
        FILE *f = fopen(o ? o : "/tmp/trim.log", "a");
        if (f) { fprintf(f, "%4d s  in use %zu MB, mapped by themselves %zu MB, free in the heaps %zu MB; held before %ld MB, after %ld MB, in %.0f ms\n", (i + 1) * 30, m.uordblks >> 20, m.hblkhd >> 20, m.fordblks >> 20, before, rss(), (b.tv_sec - a.tv_sec) * 1e3 + (b.tv_nsec - a.tv_nsec) / 1e6); fclose(f); }
    }
    return NULL;
}
__attribute__((constructor)) static void begin(void) { char n[64] = {0}; FILE *f = fopen("/proc/self/comm", "r"); if (f) { if (!fgets(n, 63, f)) n[0] = 0; fclose(f); } if (strncmp(n, "Godot", 5) && strncmp(n, "godot", 5)) return; pthread_t t; pthread_create(&t, NULL, run, NULL); }
