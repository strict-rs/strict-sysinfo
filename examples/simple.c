// Take a look at the license at the top of the repository in the LICENSE file.

#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/types.h>
#include <unistd.h>
#include <pthread.h>
#include "sysinfo.h"

static void print_field(const char *label, RString value) {
    printf("%-22s%s\n", label, value ? value : "(unavailable)");
    sysinfo_rstring_free(value);
}

void print_process(CProcess process) {
    RString exe = sysinfo_process_executable_path(process);
    printf("process[%d]: parent: %d,\n"
           "             cpu_usage: %f,\n"
           "             memory: %zu,\n"
           "             virtual memory: %zu,\n"
           "             executable path: '%s'\n",
           sysinfo_process_pid(process),
           sysinfo_process_parent_pid(process),
           sysinfo_process_cpu_usage(process),
           sysinfo_process_memory(process),
           sysinfo_process_virtual_memory(process),
           exe ? exe : "(unavailable)");
    sysinfo_rstring_free(exe);
}

static bool task_loop(pid_t pid, void *data) {
    CSystem system = data;
    CProcess process = sysinfo_process_by_pid(system, pid);
    if (process) {
        printf("  ");
        print_process(process);
    }
    return true;
}

static void *sleeping_func(void *data) {
    sleep(3);
    return data;
}

static int check_tasks(CSystem system) {
    pthread_t thread;
    int status = pthread_create(&thread, NULL, sleeping_func, NULL);
    if (status != 0) {
        fprintf(stderr, "pthread_create: %s\n", strerror(status));
        return status;
    }
    sysinfo_refresh_processes(system);
    CProcess process = sysinfo_process_by_pid(system, getpid());
    printf("\n== Task(s) for current process: ==\n");
    if (process != NULL) {
        print_process(process);
        printf("Got %zu task(s)\n", sysinfo_process_tasks(process, task_loop, system));
    } else {
        fputs("Current process unavailable.\n", stderr);
    }
    status = pthread_join(thread, NULL);
    if (status != 0) {
        fprintf(stderr, "pthread_join: %s\n", strerror(status));
    }
    return status;
}

// Show only 10 processes.
bool process_loop(pid_t pid, CProcess process, void *data) {
    unsigned int *i = data;

    print_process(process);
    *i += 1;
    return *i < 10;
}

int main() {
    CSystem system = sysinfo_init();
    if (system == NULL) {
        fputs("Cannot initialize system information.\n", stderr);
        return EXIT_FAILURE;
    }
    CNetworks networks = sysinfo_networks_init();
    if (networks == NULL) {
        fputs("Cannot initialize network information.\n", stderr);
        sysinfo_destroy(system);
        return EXIT_FAILURE;
    }

    sysinfo_refresh_all(system);
    sysinfo_networks_refresh(networks);

    print_field("os name:", sysinfo_system_name());
    print_field("os version:", sysinfo_system_version());
    print_field("kernel version:", sysinfo_system_kernel_version());
    print_field("long os version:", sysinfo_system_long_version());
    print_field("host name:", sysinfo_system_host_name());
    print_field("cpu vendor id:", sysinfo_cpu_vendor_id(system));
    print_field("cpu brand:", sysinfo_cpu_brand(system));
    print_field("motherboard vendor:", sysinfo_motherboard_vendor_name());
    printf("cpu frequency:        %" PRIu64 "\n", sysinfo_cpu_frequency(system));
    printf("cpu cores:            %" PRIu32 "\n", sysinfo_cpu_physical_cores());
    printf("total memory:         %zu\n", sysinfo_total_memory(system));
    printf("free memory:          %zu\n", sysinfo_free_memory(system));
    printf("used memory:          %zu\n", sysinfo_used_memory(system));
    printf("total swap:           %zu\n", sysinfo_total_swap(system));
    printf("free swap:            %zu\n", sysinfo_free_swap(system));
    printf("used swap:            %zu\n", sysinfo_used_swap(system));
    printf("networks received:    %zu\n", sysinfo_networks_received(networks));
    printf("networks transmitted: %zu\n", sysinfo_networks_transmitted(networks));
    unsigned int len = 0, i = 0;
    float *cpus = NULL;
    sysinfo_cpus_usage(system, &len, &cpus);
    while (i < len) {
        printf("CPU #%u usage: %f%%\n", i, cpus[i]);
        i += 1;
    }
    free(cpus);

    // processes part
    i = 0;
    size_t nb_processes = sysinfo_processes(system, process_loop, &i);
    printf(
        "Showed %u processes (out of a total of %zu processes).\n",
        i,
        nb_processes
    );
    int task_status = check_tasks(system);
    // we can now free the CSystem and the CNetworks objects.
    sysinfo_destroy(system);
    sysinfo_networks_destroy(networks);
    return task_status == 0 ? EXIT_SUCCESS : EXIT_FAILURE;
}
