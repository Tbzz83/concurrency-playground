#include <iostream>
#include <thread>
#include <typeinfo>

class MyStruct {
    public:
        MyStruct() {}
};

int main() {
    std::cout << "lock-based-concurrent-data-structures\n";
    std::cout << "hardware threads: " << std::thread::hardware_concurrency() << '\n';


    std::cout << typeid(rref).name() << "\n";

    return 0;
}
