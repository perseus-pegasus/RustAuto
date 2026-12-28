#include <assert.h>
#include <math.h>
#include <stdio.h>

extern double ra_fmod(double x, double y);

int main(void) {
  /* Large |x/y| where x/y overflows DBL_MAX */
  double r1 = ra_fmod(1e308, 1e-308);
  assert(isfinite(r1) && r1 >= 0.0 && r1 < 1e-308);

  /* Large |x/y| >= 2^53 where trunc(x/y)*y loses precision */
  double r2 = ra_fmod(1e20, 3.0);
  double ref2 = fmod(1e20, 3.0);
  assert(r2 == ref2);

  /* Signed zero / negative dividend */
  assert(ra_fmod(-7.5, 2.0) == -1.5);
  assert(ra_fmod(6.0, 3.0) == 0.0);

  /* Special values */
  assert(isnan(ra_fmod(INFINITY, 1.0)));
  assert(isnan(ra_fmod(1.0, 0.0)));
  assert(isnan(ra_fmod(NAN, 1.0)));
  assert(ra_fmod(3.5, INFINITY) == 3.5);

  /* Subnormals */
  double sub = 1e-320;
  assert(ra_fmod(sub * 5.0, sub * 2.0) == fmod(sub * 5.0, sub * 2.0));

  printf("math_fmod_test: PASS\n");
  return 0;
}
