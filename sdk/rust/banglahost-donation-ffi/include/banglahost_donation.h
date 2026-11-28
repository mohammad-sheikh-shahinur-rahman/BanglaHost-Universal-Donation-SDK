#ifndef BANGLAHOST_DONATION_H
#define BANGLAHOST_DONATION_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct BhDonationHandle BhDonationHandle;

typedef enum BhRegion {
    BH_REGION_INTERNATIONAL = 0,
    BH_REGION_BANGLADESH = 1
} BhRegion;

typedef enum BhFrequency {
    BH_FREQUENCY_ONE_TIME = 0,
    BH_FREQUENCY_MONTHLY = 1
} BhFrequency;

typedef struct BhProviderCapabilities {
    int enabled;
    int merchant_approved;
    int supports_one_time;
    int supports_monthly;
    int supports_custom_amount;
    int supports_usd;
    int supports_bdt;
    int supports_eur;
    int supports_gbp;
} BhProviderCapabilities;

#define BH_OK 0
#define BH_ERR_NULL_PTR -1
#define BH_ERR_INVALID_UTF8 -2
#define BH_ERR_BUFFER_TOO_SMALL -3
#define BH_ERR_NOT_INITIALIZED -4
#define BH_ERR_DISABLED -5
#define BH_ERR_CONFIG -6
#define BH_ERR_VALIDATION -7
#define BH_ERR_SECURITY -8
#define BH_ERR_UNSUPPORTED -9
#define BH_ERR_UNAVAILABLE -10
#define BH_ERR_LAUNCH -11

const char* bh_donation_version(void);
BhDonationHandle* bh_donation_create(void);
void bh_donation_destroy(BhDonationHandle* handle);

int bh_donation_initialize_json(
    BhDonationHandle* handle,
    const char* json_utf8,
    char* err_buf,
    size_t err_cap
);

int bh_donation_register_host(
    BhDonationHandle* handle,
    const char* app_name,
    const char* app_version
);

int bh_donation_get_capabilities(
    BhDonationHandle* handle,
    int region,
    BhProviderCapabilities* out_caps
);

int bh_donation_start_checkout(
    BhDonationHandle* handle,
    int region,
    int frequency,
    int64_t amount_minor,
    const char* currency_code,
    int is_custom_amount,
    int recurring_consent,
    const char* app_name,
    const char* app_version,
    char* out_url_buf,
    size_t out_url_cap,
    char* err_buf,
    size_t err_cap
);

char* bh_donation_export_diagnostics_json(BhDonationHandle* handle);
void bh_donation_free_string(char* ptr);

#ifdef __cplusplus
}
#endif

#endif /* BANGLAHOST_DONATION_H */
