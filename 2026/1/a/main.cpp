#include<iostream>
#include<map>
#include<iterator>
#include <vector>

using namespace std;

int main() {
    int n;
    cin >> n;
    int m = n;
    int tmp;
    map<int, int> freq;
    while(n--) {
        cin >> tmp;
        freq[tmp]++;
    }
    vector<pair<int, int>> tosort;
    for (auto x = freq.begin(); x != freq.end(); x++) {
        tosort.push_back({x->second, x->first});
    }
    sort(tosort.rbegin(), tosort.rend());
    cout << tosort[0].second * tosort[1].second * tosort[2].second << '\n';
    return 0;
}
