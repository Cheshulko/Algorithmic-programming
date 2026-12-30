// https://leetcode.com/problems/kth-distinct-string-in-an-array

class Solution {
   public:
    string kthDistinct(vector<string>& arr, int k) {
        map<string, int> seen;
        string ans = "";
        for (int i = 0; i < arr.size(); ++i) {
            seen[arr[i]] += 1;
        }

        for (int i = 0; i < arr.size(); ++i) {
            if (seen[arr[i]] == 1) {
                --k;
                if (k == 0) {
                    ans = arr[i];
                    break;
                }
            }
        }

        return ans;
    }
};