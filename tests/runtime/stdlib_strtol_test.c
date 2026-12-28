#include <assert.h>
#include <errno.h>
#include <limits.h>
#include <stdio.h>
#include <string.h>

__asm__(
    ".bss\n"
    ".balign 16\n"
    ".globl __HEAP_BEGIN\n"
    "__HEAP_BEGIN:\n"
    ".space 1024\n"
    ".globl __HEAP_END\n"
    "__HEAP_END:\n"
    ".previous\n");

extern unsigned long ra_strtoul(const char *nptr, char **endptr, int base);
extern long ra_strtol(const char *nptr, char **endptr, int base);

int main(void) {
  char *end = NULL;

  /* Invalid base checks (base == 1 and base > 36) */
  errno = 0;
  assert(ra_strtoul("123", &end, 1) == 0UL);
  assert(errno == EINVAL && strcmp(end, "123") == 0);

  errno = 0;
  assert(ra_strtol("123", &end, 37) == 0L);
  assert(errno == EINVAL && strcmp(end, "123") == 0);

  /* "0x" without hex digits must stop at 'x', not rewind to nptr */
  errno = 0;
  assert(ra_strtoul("0x", &end, 0) == 0UL);
  assert(strcmp(end, "x") == 0);

  errno = 0;
  assert(ra_strtol("0Xzz", &end, 16) == 0L);
  assert(strcmp(end, "Xzz") == 0);

  /* Valid hex */
  assert(ra_strtoul("0x2a", &end, 0) == 42UL && *end == '\0');

  /* Exact LONG_MIN without signed overflow UB */
  char min_buf[32];
  snprintf(min_buf, sizeof(min_buf), "%ld", LONG_MIN);
  errno = 0;
  assert(ra_strtol(min_buf, &end, 10) == LONG_MIN);
  assert(errno == 0 && *end == '\0');

  printf("stdlib_strtol_test: PASS\n");
  return 0;
}
