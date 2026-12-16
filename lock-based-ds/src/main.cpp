#include <iostream>
#include <thread>

int main() {
    std::cout << "lock-based-concurrent-data-structures\n";
    std::cout << "hardware threads: " << std::thread::hardware_concurrency() << '\n';
    return 0;
}
