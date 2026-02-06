// API Client for Camera Hub
const API_BASE = '/api';

const API = {
    // Helper function for making requests
    async request(endpoint, options = {}) {
        const url = `${API_BASE}${endpoint}`;
        const config = {
            headers: {
                'Content-Type': 'application/json',
                ...options.headers
            },
            ...options
        };

        try {
            const response = await fetch(url, config);
            const data = await response.json();
            
            if (!response.ok) {
                throw new Error(data.error || `HTTP ${response.status}`);
            }
            
            return data;
        } catch (error) {
            console.error(`API Error (${endpoint}):`, error);
            throw error;
        }
    },

    // Sources
    async getSources() {
        return this.request('/sources');
    },

    // Cameras
    async getCameras() {
        return this.request('/cameras');
    },

    async createCamera(id, device) {
        return this.request('/cameras/create', {
            method: 'POST',
            body: JSON.stringify({ id, device })
        });
    },

    async deleteCamera(id) {
        return this.request(`/cameras/${id}`, {
            method: 'DELETE'
        });
    },

    // Routes
    async getRoutes() {
        return this.request('/routes');
    },

    async createRoute(input, outputs) {
        return this.request('/routes', {
            method: 'POST',
            body: JSON.stringify({ input, outputs })
        });
    },

    async deleteRoute(id) {
        return this.request(`/routes/${id}`, {
            method: 'DELETE'
        });
    },

    // Stats
    async getStats() {
        return this.request('/stats');
    },

    // Health
    async healthCheck() {
        return this.request('/health');
    }
};
