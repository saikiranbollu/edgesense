/* The same motor states in the older C style, with one forgotten case.
 * Build: cc -Wall -Wextra c_comparison/missing_case.c -o motor && ./motor */
#include <stdio.h>

#define STATE_IDLE                0
#define STATE_NORMAL              1
#define STATE_WARNING             2
#define STATE_CRITICAL            3
#define STATE_SENSOR_DISCONNECTED 4 /* added six months later */

static const char *describe(int state)
{
    const char *text = "motor is fine";

    switch (state) {
    case STATE_IDLE:     text = "waiting for samples"; break;
    case STATE_WARNING:  text = "elevated vibration";  break;
    case STATE_CRITICAL: text = "stop the motor";      break;
    }
    return text;
}

int main(void)
{
    int state = STATE_SENSOR_DISCONNECTED;
    int peak  = 0;
    int axis  = -1;

    printf("cable unplugged -> %s (peak=%d, axis=%d)\n", describe(state), peak, axis);
    return 0;
}
