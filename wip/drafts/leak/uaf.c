#include <stdlib.h>
#include <stdio.h>
#include <unistd.h>
char *volatile p;
void gives(void) { free(p); }
void asks(void) { p = malloc(500); }
int main(int c, char **v) { asks(); for (int i = 0; i < 100000; i++) { char *q = malloc(300 + i % 700); q[0] = 1; q = realloc(q, 900); q[899] = 2; free(q); } if (c > 1) { p[512] = 1; } gives(); p[8] = 1; puts("nothing noticed"); return 0; }
