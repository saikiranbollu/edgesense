/* Two drivers, one pin. C builds this without a warning. */
#include <stdint.h>

#define GPIO_OUT (*(volatile uint32_t *)0x60004004)

#define STATUS_LED_PIN 10
#define BUZZER_PIN     10

void status_led_toggle(void) {
    GPIO_OUT ^= 1u << STATUS_LED_PIN;
}

void buzzer_on(void) {
    GPIO_OUT |= 1u << BUZZER_PIN;
}
