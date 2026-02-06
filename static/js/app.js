// Main Application Logic

// Global state
let currentSources = [];
let currentCameras = [];
let currentRoutes = [];

// Initialize application
document.addEventListener('DOMContentLoaded', () => {
    console.log('Camera Hub Admin Panel loaded');
    
    // Setup modal handlers
    Modal.setupCloseHandlers();
    
    // Setup event listeners
    setupEventListeners();
    
    // Initial data load
    loadAllData();
    
    // Connect WebSocket for real-time updates
    wsManager.connect();
    wsManager.on('stats_update', handleStatsUpdate);
});

// Setup Event Listeners
function setupEventListeners() {
    // Refresh button
    document.getElementById('refresh-btn').addEventListener('click', loadAllData);
    
    // Create camera modal
    document.getElementById('create-camera-btn').addEventListener('click', () => {
        Modal.open('create-camera-modal');
    });
    
    document.getElementById('create-camera-submit').addEventListener('click', handleCreateCamera);
    
    // Create route modal
    document.getElementById('create-route-btn').addEventListener('click', () => {
        populateRouteModal();
        Modal.open('create-route-modal');
    });
    
    document.getElementById('create-route-submit').addEventListener('click', handleCreateRoute);
}

// Data Loading
async function loadAllData() {
    try {
        // Load all data in parallel
        const [sourcesRes, camerasRes, routesRes, statsRes] = await Promise.all([
            API.getSources(),
            API.getCameras(),
            API.getRoutes(),
            API.getStats()
        ]);
        
        // Update current state
        currentSources = sourcesRes.data.sources || [];
        currentCameras = camerasRes.data.cameras || [];
        currentRoutes = routesRes.data.routes || [];
        
        // Render tables
        Table.renderSources(currentSources);
        Table.renderCameras(currentCameras);
        Table.renderRoutes(currentRoutes);
        Table.renderNodes(statsRes.data.nodes || []);
        
        // Update stats
        Stats.update(statsRes.data);
        
        console.log('Data loaded successfully');
    } catch (error) {
        console.error('Failed to load data:', error);
        Toast.error('Failed to load data: ' + error.message);
    }
}

// WebSocket Stats Update Handler
function handleStatsUpdate(message) {
    const data = message.data;
    
    // Update tables if data changed
    if (data.sources) {
        currentSources = data.sources;
        Table.renderSources(data.sources);
    }
    
    if (data.cameras) {
        currentCameras = data.cameras;
        Table.renderCameras(data.cameras);
    }
    
    if (data.routes) {
        currentRoutes = data.routes;
        Table.renderRoutes(data.routes);
    }
    
    if (data.nodes) {
        Table.renderNodes(data.nodes);
    }
}

// Create Camera Handler
async function handleCreateCamera() {
    const id = document.getElementById('camera-id').value.trim();
    const device = document.getElementById('camera-device').value.trim();
    
    if (!id || !device) {
        Toast.error('Please fill in all fields');
        return;
    }
    
    try {
        await API.createCamera(id, device);
        Toast.success(`Camera ${id} created successfully`);
        Modal.close('create-camera-modal');
        
        // Clear form
        document.getElementById('camera-id').value = '';
        document.getElementById('camera-device').value = '';
        
        // Reload data
        loadAllData();
    } catch (error) {
        Toast.error('Failed to create camera: ' + error.message);
    }
}

// Delete Camera Handler
async function deleteCamera(id) {
    if (!confirm(`Are you sure you want to delete camera ${id}?`)) {
        return;
    }
    
    try {
        await API.deleteCamera(id);
        Toast.success(`Camera ${id} deleted successfully`);
        loadAllData();
    } catch (error) {
        Toast.error('Failed to delete camera: ' + error.message);
    }
}

// Populate Route Modal
function populateRouteModal() {
    const inputSelect = document.getElementById('route-input');
    const outputsDiv = document.getElementById('route-outputs');
    
    // Populate input sources
    inputSelect.innerHTML = '<option value="">-- Select Source --</option>';
    currentSources.forEach(source => {
        const option = document.createElement('option');
        option.value = source.id;
        option.textContent = `${source.id} (${source.source_type})`;
        inputSelect.appendChild(option);
    });
    
    // Populate output cameras
    if (currentCameras.length === 0) {
        outputsDiv.innerHTML = '<div class="empty-state">No cameras available</div>';
    } else {
        outputsDiv.innerHTML = currentCameras.map(camera => `
            <div class="checkbox-item">
                <label>
                    <input type="checkbox" value="${camera.id}" class="route-output-checkbox">
                    ${camera.id} (${camera.device})
                </label>
            </div>
        `).join('');
    }
}

// Create Route Handler
async function handleCreateRoute() {
    const input = document.getElementById('route-input').value;
    
    if (!input) {
        Toast.error('Please select an input source');
        return;
    }
    
    const outputCheckboxes = document.querySelectorAll('.route-output-checkbox:checked');
    const outputs = Array.from(outputCheckboxes).map(cb => cb.value);
    
    if (outputs.length === 0) {
        Toast.error('Please select at least one output camera');
        return;
    }
    
    try {
        await API.createRoute(input, outputs);
        Toast.success('Route created successfully');
        Modal.close('create-route-modal');
        loadAllData();
    } catch (error) {
        Toast.error('Failed to create route: ' + error.message);
    }
}

// Delete Route Handler
async function deleteRoute(id) {
    if (!confirm('Are you sure you want to delete this route?')) {
        return;
    }
    
    try {
        await API.deleteRoute(id);
        Toast.success('Route deleted successfully');
        loadAllData();
    } catch (error) {
        Toast.error('Failed to delete route: ' + error.message);
    }
}

// Error Handler
window.addEventListener('error', (event) => {
    console.error('Global error:', event.error);
});

window.addEventListener('unhandledrejection', (event) => {
    console.error('Unhandled promise rejection:', event.reason);
});
