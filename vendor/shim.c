/* The few MSVC runtime symbols WebView2LoaderStatic.lib needs, for MinGW. */
#include <windows.h>
#include <limits.h>
#include <stdlib.h>
void *nt_new(size_t n, const void *t) __asm__("\"??2@YAPEAX_KAEBUnothrow_t@std@@@Z\"");
void *nt_new(size_t n, const void *t) { (void)t; return malloc(n); }
void nt_del(void *p, size_t n) __asm__("\"??3@YAXPEAX_K@Z\"");
void nt_del(void *p, size_t n) { (void)n; free(p); }
const char nt __asm__("\"?nothrow@std@@3Unothrow_t@1@B\"") = 0;
__attribute__((section(".tls$ZZZ"))) int _Init_thread_epoch = INT_MIN;
void _Init_thread_header(volatile LONG *once) {
    for (;;) {
        LONG v = InterlockedCompareExchange(once, -1, 0);
        if (v != -1) return;
        Sleep(1);
    }
}
void _Init_thread_footer(volatile LONG *once) { InterlockedExchange(once, INT_MIN); }
ULONG_PTR __security_cookie = 0x2B992DDFA232ULL;
void __security_check_cookie(ULONG_PTR c) { (void)c; }
