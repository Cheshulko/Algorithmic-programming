// https://leetcode.com/problems/find-all-groups-of-farmland

class Solution {
   public:
    vector<vector<int>> findFarmland(vector<vector<int>>& land) {
        const int n = land.size(), m = land[0].size();

        vector<vector<int>> ans;
        for (int i = 0; i < n; ++i) {
            int j = 0;
            while (j < m) {
                if (land[i][j] == 1) {
                    int end_i = i, start_j = j;
                    while (j + 1 < m && land[i][j + 1] == 1) {
                        j += 1;
                    }
                    while (end_i + 1 < n && land[end_i + 1][j] == 1) {
                        end_i += 1;
                    }
                    for (int ii = i; ii <= end_i; ++ii) {
                        for (int jj = start_j; jj <= j; ++jj) {
                            land[ii][jj] = 2;
                        }
                    }
                    ans.push_back({i, start_j, end_i, j});
                } else {
                    j += 1;
                }
            }
        }

        return ans;
    }
};