import { AppRegistry } from 'react-native';
import App from './src/App';
import { name as appName } from './package.json';

// Create stylesheet
const style = document.createElement('style');
style.type = 'text/css';


// Inject stylesheet
document.head.appendChild(style);

AppRegistry.registerComponent(appName, () => App);
AppRegistry.runApplication(appName, {
  initialProps: {},
  rootTag: document.getElementById('root'),
});
