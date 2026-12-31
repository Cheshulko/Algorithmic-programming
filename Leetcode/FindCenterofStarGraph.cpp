// https://leetcode.com/problems/find-center-of-star-graph

class Solution {
   public:
    int findCenter(vector<vector<int>>& edges) {
        int n = edges.size() + 1;

        vector<vector<int>> adj(n, vector<int>());
        for (auto& edge : edges) {
            adj[edge[0] - 1].push_back(edge[1] - 1);
            adj[edge[1] - 1].push_back(edge[0] - 1);
        }

        for (int i = 0; i < n; ++i) {
            if (adj[i].size() > 1) {
                return i + 1;
            }
        }

        return -1;
    }
};