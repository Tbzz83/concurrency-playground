#include <condition_variable>
template<typename T>
class threadsafe_queue
{
    private:
        mutable std::mutex mut;
        std::queue<T> data_queue;
        std::condition_variable data_cond;

    public:
        // Default constructor
        threadsafe_queue()
        {}

};
