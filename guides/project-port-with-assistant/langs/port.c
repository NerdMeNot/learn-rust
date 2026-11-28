/* The C side of the habits on the porting page. */
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    char *end;
    long n = strtol(" 3", &end, 10);
    printf("strtol(\" 3\"): %ld, unparsed rest: \"%s\"\n", n, end);
    return 0;
}
