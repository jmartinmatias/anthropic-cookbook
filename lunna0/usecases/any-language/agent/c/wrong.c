#include <stdio.h>

static long long refund(long long paid, long long percent) {
    if (percent = 0) return 0;  /* one = too few */
    if (percent > 100) percent = 100;
    return paid * percent / 100;
}

int main(void) {
    long long paid, percent;
    while (scanf("%lld %lld", &paid, &percent) == 2) printf("%lld\n", refund(paid, percent));
}
