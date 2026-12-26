#ifndef PALETTE_RATTLE_H
#define PALETTE_RATTLE_H

#include <stddef.h>

#ifdef __cplusplus
extern "C" {
#endif

/*
 * Proved scalar overflow-safe binary64 hypot(a[i], b[i]) for CIEDE2000 chroma.
 * Preconditions:
 *   - a_ptr, b_ptr, out_ptr are non-NULL when len > 0
 *   - out_ptr does not alias a_ptr or b_ptr
 *   - a_len == b_len == out_len
 */
void palette_rattle_hypot_base(
    const double *a_ptr, size_t a_len,
    const double *b_ptr, size_t b_len,
    double *out_ptr, size_t out_len);

/*
 * Proved 4-lane f64x4 AVX2+FMA batch hypot(a[i], b[i]) (0-ULP == base).
 * Preconditions:
 *   - a_ptr, b_ptr, out_ptr are non-NULL when len > 0
 *   - out_ptr does not alias a_ptr or b_ptr
 *   - a_len == b_len == out_len
 */
void palette_rattle_hypot_opt(
    const double *a_ptr, size_t a_len,
    const double *b_ptr, size_t b_len,
    double *out_ptr, size_t out_len);

/*
 * Proved scalar binary64 Cody-Waite/Estrin exp(inp[i]) (<= 1 ULP).
 * Preconditions:
 *   - inp_ptr, out_ptr are non-NULL when len > 0
 *   - out_ptr does not alias inp_ptr
 *   - inp_len == out_len
 */
void palette_rattle_exp_base(
    const double *inp_ptr, size_t inp_len,
    double *out_ptr, size_t out_len);

/*
 * Proved 4-lane f64x4 AVX2+FMA batch exp(inp[i]) (0-ULP == base).
 * Preconditions:
 *   - inp_ptr, out_ptr are non-NULL when len > 0
 *   - out_ptr does not alias inp_ptr
 *   - inp_len == out_len
 */
void palette_rattle_exp_opt(
    const double *inp_ptr, size_t inp_len,
    double *out_ptr, size_t out_len);

/*
 * Proved scalar binary64 CIEDE2000 delta_theta:
 *   out[i] = 30.0 * exp(-(((h_bar_prime[i] - 275.0) * 0.04)^2))
 * Preconditions:
 *   - h_ptr, out_ptr are non-NULL when len > 0
 *   - out_ptr does not alias h_ptr
 *   - h_len == out_len
 */
void palette_rattle_delta_theta_base(
    const double *h_ptr, size_t h_len,
    double *out_ptr, size_t out_len);

/*
 * Proved 4-lane f64x4 AVX2+FMA batch CIEDE2000 delta_theta (0-ULP == base).
 * Preconditions:
 *   - h_ptr, tmp_ptr, out_ptr are non-NULL when len > 0
 *   - tmp_ptr and out_ptr are pairwise disjoint and do not alias h_ptr
 *   - h_len == tmp_len == out_len
 */
void palette_rattle_delta_theta_opt(
    const double *h_ptr, size_t h_len,
    double *tmp_ptr, size_t tmp_len,
    double *out_ptr, size_t out_len);

#ifdef __cplusplus
}
#endif

#endif /* PALETTE_RATTLE_H */
