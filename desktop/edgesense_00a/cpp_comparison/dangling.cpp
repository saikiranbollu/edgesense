#include <cstdint>
#include <cstdio>
#include <vector>

int main() {
    std::vector<int16_t> samples = {412, 430, 515, 488};
    const int16_t& first = samples[0];

    samples.push_back(640);

    std::printf("first reading: %d\n", first);
}
