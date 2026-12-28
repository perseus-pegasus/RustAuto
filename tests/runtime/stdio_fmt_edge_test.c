#include <assert.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>

extern int ra_snprintf(char *buf, size_t size, const char *fmt, ...);

int main(void) {
  char buf[128];

  /* Signed ptrdiff_t %zd / %zi must preserve negative values */
  ptrdiff_t neg = -42;
  int n = ra_snprintf(buf, sizeof(buf), "%zd %zi", neg, neg);
  assert(n > 0 && strcmp(buf, "-42 -42") == 0);

  /* Large finite double >= 2^64 must format without (unsigned long long) UB */
  double big = 1e25;
  n = ra_snprintf(buf, sizeof(buf), "%.0f", big);
  assert(n == 26 && buf[0] == '1');
  for (int i = 0; i < n; ++i)
    assert(buf[i] >= '0' && buf[i] <= '9');

  printf("stdio_fmt_edge_test: PASS\n");
  return 0;
}
