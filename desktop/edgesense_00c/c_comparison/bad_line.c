#include <stdio.h>
#include <stdlib.h>
#include <string.h>

int main(void) {
    const char *line = "130, BAD_DATA, 10, 20";

    int x = atoi(strchr(line, ',') + 1);

    printf("x = %d\n", x);
    printf("%s\n", abs(x) < 500 ? "motor is calm" : "ALERT");
}
