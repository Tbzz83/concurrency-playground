#include <iostream>
#include <thread>
#include "queue.h"

class MyStruct {
    public:
        MyStruct() {}
};

int main() {
    std::cout << "lock-based-concurrent-data-structures\n";
    std::cout << "hardware threads: " << std::thread::hardware_concurrency() << '\n';

    threadsafe_queue<int> q{};

    return 0;
}
