// usage PID: CPU nanoseconds and instructions of a macOS process (0 where the machine has no counter).
#include <libproc.h>
#include <mach/mach_time.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/resource.h>
int main(int n, char **v) { struct rusage_info_v4 r; mach_timebase_info_data_t t; mach_timebase_info(&t); if (n < 2 || proc_pid_rusage(atoi(v[1]), RUSAGE_INFO_V4, (rusage_info_t *)&r)) return 1; printf("%llu %llu\n", (r.ri_user_time + r.ri_system_time) * t.numer / t.denom, r.ri_instructions); }
