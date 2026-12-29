#include <stdlib.h>
#include <string.h>
#include <stdio.h>
int main(void) { for (int i = 0; i < 200000; i++) { char *p = malloc(100); p[0] = 1; if (i > 1000) memset(p, 1, 100 + 40); free(p); } puts("nothing noticed"); return 0; }
