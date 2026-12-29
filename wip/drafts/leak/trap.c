// Every piece of memory between so and so large gets a page of its own, laid against the end of it, with a shut one behind; given back, the page is shut as well and stays so for a long time.
// Whoever writes beside a piece, or on one (or reads one) that has been given back, is caught there and then: who it is, who had asked for it, and who had given it back.
//   TRAP_LO, TRAP_HI: how large (bytes);  TRAP_AFTER: seconds from the start on;  TRAP_LOG: where to write
#define _GNU_SOURCE
#include <dlfcn.h>
#include <errno.h>
#include <execinfo.h>
#include <fcntl.h>
#include <malloc.h>
#include <pthread.h>
#include <signal.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/syscall.h>
#include <time.h>
#include <unistd.h>
#define SLOT 8192ul
#define N (1ul << 21)
#define DEEP 14
typedef struct { void *a[DEEP], *f[DEEP]; uint32_t size; int ta, tf; uint8_t na, nf, on; float when; } Meta;
static char *base; static Meta *meta; static uint32_t *ring; static uint64_t head, tail; static uint64_t fresh;
static pthread_spinlock_t lk; static size_t lo = 200, hi = 4080; static double after = 60; static int ready, armed; static __thread int in; static struct timespec t0;
static void *(*r_malloc)(size_t), *(*r_calloc)(size_t, size_t), *(*r_realloc)(void *, size_t); static void (*r_free)(void *); static size_t (*r_usable)(void *);
static struct sigaction theirs; static int have; static int out = 2; static uint64_t count, most;
static double now(void) { struct timespec t; clock_gettime(CLOCK_MONOTONIC, &t); return t.tv_sec - t0.tv_sec + (t.tv_nsec - t0.tv_nsec) * 1e-9; }
static void names(const char *what, void **v, int n) { dprintf(out, "%s\n", what); backtrace_symbols_fd(v, n, out); }
static void caught(int s, siginfo_t *i, void *u) {
    char *p = i->si_addr; in = 1;
    if (base && p >= base && p < base + N * SLOT) {
        size_t k = (p - base) / SLOT; Meta *m = &meta[k]; size_t begin = 4096 - ((m->size + 15) & ~15ul), at = (p - base) % SLOT;
        greg_t *r = ((ucontext_t *)u)->uc_mcontext.gregs; int wr = (r[REG_ERR] & 2) != 0;
        dprintf(out, "\n=== TRAP after %.1f s: thread %ld %s %ld bytes %s a piece of %u bytes that %s\n", now(), syscall(SYS_gettid), wr ? "WRITES" : "reads",
                at >= begin ? (long)(at - begin) : (long)(begin - at), at >= begin ? "from the beginning of" : "before the beginning of", m->size, m->on ? "is in use" : "has been given back");
        void *v[40]; int n = backtrace(v, 40); names("-- who does it:", v, n);
        dprintf(out, "(at %p)\n", (void *)r[REG_RIP]);
        dprintf(out, "asked for by thread %d", m->ta); names(":", m->a, m->na);
        if (!m->on) { dprintf(out, "given back by thread %d, %.3f s ago", m->tf, now() - m->when); names(":", m->f, m->nf); }
        dprintf(out, "=== so many pieces have been through here: %lu, never more than %lu at once\n", count, most);
        syscall(SYS_exit_group, 99);
    }
    if (have && theirs.sa_flags & SA_SIGINFO) theirs.sa_sigaction(s, i, u); else if (have && theirs.sa_handler > SIG_IGN) theirs.sa_handler(s); else { signal(s, SIG_DFL); raise(s); }
}
static void mine(void) { struct sigaction a; memset(&a, 0, sizeof a); a.sa_sigaction = caught; a.sa_flags = SA_SIGINFO | SA_ONSTACK | SA_NODEFER; ((int (*)(int, const struct sigaction *, struct sigaction *))dlsym(RTLD_NEXT, "sigaction"))(SIGSEGV, &a, NULL); }
int sigaction(int s, const struct sigaction *a, struct sigaction *o) {
    static int (*r)(int, const struct sigaction *, struct sigaction *); if (!r) r = dlsym(RTLD_NEXT, "sigaction");
    if (s == SIGSEGV && ready) { if (o) { if (have) *o = theirs; else memset(o, 0, sizeof *o); } if (a) { theirs = *a; have = 1; } return 0; }
    return r(s, a, o);
}
sighandler_t signal(int s, sighandler_t h) { struct sigaction a, o; memset(&a, 0, sizeof a); a.sa_handler = h; a.sa_flags = SA_RESTART; if (sigaction(s, &a, &o)) return SIG_ERR; return o.sa_handler; }
__attribute__((constructor)) static void begin(void) {
    if (ready) return;
    clock_gettime(CLOCK_MONOTONIC, &t0); in = 1;
    r_malloc = dlsym(RTLD_NEXT, "malloc"); r_calloc = dlsym(RTLD_NEXT, "calloc"); r_realloc = dlsym(RTLD_NEXT, "realloc"); r_free = dlsym(RTLD_NEXT, "free"); r_usable = dlsym(RTLD_NEXT, "malloc_usable_size");
    char *e; if ((e = getenv("TRAP_LO"))) lo = atol(e); if ((e = getenv("TRAP_HI"))) hi = atol(e); if ((e = getenv("TRAP_AFTER"))) after = atof(e);
    if ((e = getenv("TRAP_LOG"))) { int f = open(e, O_CREAT | O_WRONLY | O_APPEND, 0644); if (f >= 0) out = f; }
    char n[64] = {0}; FILE *f = fopen("/proc/self/comm", "r"); if (f) { if (!fgets(n, 63, f)) n[0] = 0; fclose(f); }
    if (strncasecmp(n, "godot", 5) && !getenv("TRAP_ANY")) { in = 0; return; }
    base = mmap(NULL, N * SLOT, PROT_NONE, MAP_PRIVATE | MAP_ANONYMOUS | MAP_NORESERVE, -1, 0);
    meta = mmap(NULL, N * sizeof(Meta), PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS | MAP_NORESERVE, -1, 0);
    ring = mmap(NULL, N * 4, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS | MAP_NORESERVE, -1, 0);
    if (base == MAP_FAILED || meta == MAP_FAILED || ring == MAP_FAILED) { dprintf(out, "no room for the trap\n"); base = NULL; in = 0; return; }
    pthread_spin_init(&lk, 0); void *v[4]; backtrace(v, 4); mine(); ready = 1; in = 0;
}
static inline int wants(size_t n) {
    if (!ready || in || n < lo || n > hi) return 0;
    if (!armed) { if (now() < after) return 0; armed = 1; dprintf(out, "the trap is set after %.0f s, for %zu to %zu bytes\n", now(), lo, hi); }
    return 1;
}
static void *lay(size_t n) {
    in = 1; uint64_t k;
    pthread_spin_lock(&lk);
    if (fresh < N) k = fresh++; else if (tail < head) k = ring[tail++ % N]; else { pthread_spin_unlock(&lk); in = 0; return NULL; }
    count++; if (count - head > most) most = count - head;
    pthread_spin_unlock(&lk);
    char *p = base + k * SLOT; if (mprotect(p, 4096, PROT_READ | PROT_WRITE)) { in = 0; return NULL; }
    Meta *m = &meta[k]; m->size = n; m->on = 1; m->ta = syscall(SYS_gettid); void *v[DEEP + 2]; int d = backtrace(v, DEEP + 2); m->na = d > 2 ? d - 2 : 0; memcpy(m->a, v + 2, m->na * sizeof(void *));
    in = 0; return p + 4096 - ((n + 15) & ~15ul);
}
static inline int ours(void *p) { return base && (char *)p >= base && (char *)p < base + N * SLOT; }
static void shut(void *q) {
    int was = in; in = 1; size_t k = ((char *)q - base) / SLOT; Meta *m = &meta[k];
    if (!m->on) { dprintf(out, "\n=== TRAP: thread %ld gives back a piece of %u bytes a second time\n", syscall(SYS_gettid), m->size); void *v[40]; names("-- who does it:", v, backtrace(v, 40)); names("asked for by:", m->a, m->na); names("given back by:", m->f, m->nf); syscall(SYS_exit_group, 98); }
    m->on = 0; m->tf = syscall(SYS_gettid); m->when = now(); void *v[DEEP + 2]; int d = backtrace(v, DEEP + 2); m->nf = d > 2 ? d - 2 : 0; memcpy(m->f, v + 2, m->nf * sizeof(void *));
    mmap(base + k * SLOT, 4096, PROT_NONE, MAP_PRIVATE | MAP_ANONYMOUS | MAP_NORESERVE | MAP_FIXED, -1, 0);
    pthread_spin_lock(&lk); ring[head++ % N] = k; pthread_spin_unlock(&lk); in = was;
}
// (dlsym itself asks for a little before we know where the real one is)
static char early[65536]; static size_t used;
static void *little(size_t n) { size_t a = (used + 15) & ~15ul; used = a + n; return used <= sizeof early ? early + a : NULL; }
static inline int isearly(void *p) { return (char *)p >= early && (char *)p < early + sizeof early; }
void *malloc(size_t n) { if (!r_malloc) return little(n); void *p; if (wants(n) && (p = lay(n))) return p; return r_malloc(n); }
void *calloc(size_t a, size_t b) { if (!r_calloc) return little(a * b); void *p; if (b && a <= hi / b && wants(a * b) && (p = lay(a * b))) return p; return r_calloc(a, b); }
void free(void *p) { if (!p || isearly(p)) return; if (ours(p)) { shut(p); return; } if (r_free) r_free(p); }
size_t malloc_usable_size(void *p) { if (!p) return 0; if (ours(p)) return (meta[((char *)p - base) / SLOT].size + 15) & ~15ul; return r_usable ? r_usable(p) : 0; }
void *realloc(void *p, size_t n) {
    if (!p) return malloc(n); if (!n) { free(p); return NULL; }
    if (isearly(p)) { void *q = malloc(n); if (q) memcpy(q, p, n); return q; }
    if (!ours(p)) return r_realloc(p, n);
    size_t old = meta[((char *)p - base) / SLOT].size; void *q = malloc(n); if (!q) return NULL; memcpy(q, p, old < n ? old : n); shut(p); return q;
}
