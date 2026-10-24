using namespace std;
#include <iostream>
#include <vector>
int main() {
  int t;
  cin >> t;
  for (int as = 0; as < t; as++) {
    int n, k;

    cin >> n >> k;
    vector<vector<int>> a(n);
    int sub;
    int kIndex = 0;
    for (int i = 0; i < n; i++) {
      cin >> sub;
      a[kIndex].push_back(sub);
      if ((float)n / k == (int)n / k) {
        kIndex++;
      }
    }
    vector<int> b;
    for (const auto &vec : a) {
      if (vec.empty()) {
        continue;
      }
      int maxi = vec[0];
      for (int i = 0; i < vec.size(); i++) {
        if (vec[i] > maxi) {
          maxi = vec[i];
        }
      }
      b.push_back(maxi);
    }
    int mini = 0;
    for (int i = 0; i < n / k; i++) {
      if (b[i] == mini) {
        mini++;
        i = 0;
      }
    }
    cout << mini << endl;
  }
}
