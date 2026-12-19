#include <stdint.h>
#include <stdbool.h>
#include <stddef.h>
#include <string.h>

/* Stable C ABI for Rust side. Real WiFi bring-up is done by Bouffalo SDK
 * (SYSINIT/platform). This bridge only forwards connect/status calls.
 */

#ifdef HASARD_SDK_C

#include "wifi_mgmr_ext.h"
#include "async_event.h"

static volatile uint32_t g_last_event;
static volatile int g_connected;

static void evt_cb(async_input_event_t ev, void *priv)
{
    (void)priv;
    if (!ev) return;
    g_last_event = (uint32_t)ev->code;
    if (ev->code == CODE_WIFI_ON_CONNECTED || ev->code == CODE_WIFI_ON_GOT_IP) g_connected = 1;
    if (ev->code == CODE_WIFI_ON_DISCONNECT || ev->code == CODE_WIFI_ON_AP_STA_DISCONNECTED) g_connected = 0;
}

int hasard_c_wifi_init(void)
{
    /* WiFi stack is started by SDK SYSINIT; we only hook events. */
    async_register_event_filter(EV_WIFI, evt_cb, NULL);
    return 0;
}

int hasard_c_wifi_join(const uint8_t *ssid, uint16_t ssid_len, const uint8_t *pass, uint16_t pass_len)
{
    wifi_mgmr_sta_connect_params_t p;
    memset(&p, 0, sizeof(p));
    if (ssid_len > sizeof(p.ssid)-1) ssid_len = sizeof(p.ssid)-1;
    if (pass_len > sizeof(p.key)-1) pass_len = sizeof(p.key)-1;
    memcpy(p.ssid, ssid, ssid_len); p.ssid[ssid_len] = 0;
    memcpy(p.key, pass, pass_len); p.key[pass_len] = 0;
    p.use_dhcp = 1;
    strncpy(p.akm_str, pass_len ? "WPA2" : "OPEN", sizeof(p.akm_str)-1);
    p.timeout_ms = 15000;
    return wifi_mgmr_sta_connect(&p);
}

int hasard_c_wifi_disconnect(void) { wifi_sta_disconnect(); g_connected = 0; return 0; }
int hasard_c_wifi_is_connected(void) { return g_connected; }
uint32_t hasard_c_wifi_last_event(void) { return g_last_event; }
int hasard_c_wifi_send_frame(const uint8_t *frame, uint16_t len) { (void)frame; (void)len; return -1; }

#else

int hasard_c_wifi_init(void) { return -1; }
int hasard_c_wifi_join(const uint8_t *ssid, uint16_t ssid_len, const uint8_t *pass, uint16_t pass_len) { (void)ssid;(void)ssid_len;(void)pass;(void)pass_len; return -1; }
int hasard_c_wifi_disconnect(void) { return -1; }
int hasard_c_wifi_is_connected(void) { return 0; }
uint32_t hasard_c_wifi_last_event(void) { return 0; }
int hasard_c_wifi_send_frame(const uint8_t *frame, uint16_t len) { (void)frame;(void)len; return -1; }

#endif
